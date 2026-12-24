#[derive(Clone, Copy, Default)]
pub struct GpuUsage {
    pub app_pct: f32,
    pub sys_pct: f32,
}

#[cfg(target_os = "windows")]
mod win_pdh {
    use super::GpuUsage;
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::ptr;

    #[repr(C)]
    struct PdhFmtCounterValueItem {
        sz_name: *mut u16,
        fmt_value: PdhFmtCounterValue,
    }

    #[repr(C)]
    union PdhFmtCounterValueUnion {
        long_value: i32,
        double_value: f64,
        large_value: i64,
    }

    #[repr(C)]
    struct PdhFmtCounterValue {
        c_status: u32,
        val: PdhFmtCounterValueUnion,
    }

    type PdhOpenQueryW = unsafe extern "system" fn(*const u16, usize, *mut isize) -> u32;
    type PdhAddEnglishCounterW =
        unsafe extern "system" fn(isize, *const u16, usize, *mut isize) -> u32;
    type PdhCollectQueryData = unsafe extern "system" fn(isize) -> u32;
    type PdhGetFormattedCounterArrayW = unsafe extern "system" fn(
        isize,
        u32,
        *mut u32,
        *mut u32,
        *mut PdhFmtCounterValueItem,
    ) -> u32;
    type PdhCloseQuery = unsafe extern "system" fn(isize) -> u32;

    extern "system" {
        fn LoadLibraryA(lpLibFileName: *const u8) -> *mut c_void;
        fn GetProcAddress(hModule: *mut c_void, lpProcName: *const u8) -> *mut c_void;
    }

    const PDH_FMT_DOUBLE: u32 = 0x00000200;
    const PDH_MORE_DATA: u32 = 0x800007D2;

    pub struct WindowsGpuSampler {
        query: isize,
        counter: isize,
        pid_prefix: String,
        collect_fn: PdhCollectQueryData,
        get_array_fn: PdhGetFormattedCounterArrayW,
        close_fn: PdhCloseQuery,
    }

    impl WindowsGpuSampler {
        pub fn new(pid: u32) -> Option<Self> {
            unsafe {
                let pdh = LoadLibraryA(b"pdh.dll\0".as_ptr());
                if pdh.is_null() {
                    return None;
                }

                let open_ptr = GetProcAddress(pdh, b"PdhOpenQueryW\0".as_ptr());
                let add_ptr = GetProcAddress(pdh, b"PdhAddEnglishCounterW\0".as_ptr());
                let collect_ptr = GetProcAddress(pdh, b"PdhCollectQueryData\0".as_ptr());
                let array_ptr = GetProcAddress(pdh, b"PdhGetFormattedCounterArrayW\0".as_ptr());
                let close_ptr = GetProcAddress(pdh, b"PdhCloseQuery\0".as_ptr());

                if open_ptr.is_null()
                    || add_ptr.is_null()
                    || collect_ptr.is_null()
                    || array_ptr.is_null()
                    || close_ptr.is_null()
                {
                    return None;
                }

                let open_fn: PdhOpenQueryW = std::mem::transmute(open_ptr);
                let add_fn: PdhAddEnglishCounterW = std::mem::transmute(add_ptr);
                let collect_fn: PdhCollectQueryData = std::mem::transmute(collect_ptr);
                let get_array_fn: PdhGetFormattedCounterArrayW = std::mem::transmute(array_ptr);
                let close_fn: PdhCloseQuery = std::mem::transmute(close_ptr);

                let mut query: isize = 0;
                if open_fn(ptr::null(), 0, &mut query) != 0 {
                    return None;
                }

                let path: Vec<u16> = "\\GPU Engine(*)\\Utilization Percentage\0"
                    .encode_utf16()
                    .collect();
                let mut counter: isize = 0;
                if add_fn(query, path.as_ptr(), 0, &mut counter) != 0 {
                    close_fn(query);
                    return None;
                }

                // Prime initial baseline sample
                let _ = collect_fn(query);

                Some(Self {
                    query,
                    counter,
                    pid_prefix: format!("pid_{}_", pid),
                    collect_fn,
                    get_array_fn,
                    close_fn,
                })
            }
        }

        pub fn sample(&mut self) -> GpuUsage {
            unsafe {
                if (self.collect_fn)(self.query) != 0 {
                    return GpuUsage::default();
                }

                let mut buf_size: u32 = 0;
                let mut item_count: u32 = 0;
                let status = (self.get_array_fn)(
                    self.counter,
                    PDH_FMT_DOUBLE,
                    &mut buf_size,
                    &mut item_count,
                    ptr::null_mut(),
                );

                if status != PDH_MORE_DATA || buf_size == 0 {
                    return GpuUsage::default();
                }

                let mut raw_buf = vec![0u8; buf_size as usize];
                let items_ptr = raw_buf.as_mut_ptr() as *mut PdhFmtCounterValueItem;

                if (self.get_array_fn)(
                    self.counter,
                    PDH_FMT_DOUBLE,
                    &mut buf_size,
                    &mut item_count,
                    items_ptr,
                ) != 0
                {
                    return GpuUsage::default();
                }

                let items = std::slice::from_raw_parts(items_ptr, item_count as usize);

                // Group utilization by engine key ("luid_..._eng_X_engtype_Y") just like Windows Task Manager,
                // then take the busiest engine rather than summing unrelated engines across multiple GPUs.
                let mut app_engines: HashMap<String, f64> = HashMap::new();
                let mut sys_engines: HashMap<String, f64> = HashMap::new();

                for item in items {
                    if item.fmt_value.c_status != 0 || item.sz_name.is_null() {
                        continue;
                    }
                    let val = item.fmt_value.val.double_value.max(0.0);
                    if val <= 0.0 {
                        continue;
                    }

                    let mut len = 0usize;
                    while *item.sz_name.add(len) != 0 {
                        len += 1;
                    }
                    let name =
                        String::from_utf16_lossy(std::slice::from_raw_parts(item.sz_name, len));

                    // Instance format: "pid_<PID>_luid_0x..._phys_0_eng_<N>_engtype_<Type>"
                    let engine_key = match name.find("_luid_") {
                        Some(pos) => name[pos..].to_string(),
                        None => name.clone(),
                    };

                    *sys_engines.entry(engine_key.clone()).or_insert(0.0) += val;
                    if name.starts_with(&self.pid_prefix) {
                        *app_engines.entry(engine_key).or_insert(0.0) += val;
                    }
                }

                let app_max = app_engines.values().copied().fold(0.0_f64, f64::max);
                let sys_max = sys_engines.values().copied().fold(0.0_f64, f64::max);

                GpuUsage {
                    app_pct: (app_max as f32).clamp(0.0, 100.0),
                    sys_pct: (sys_max as f32).clamp(0.0, 100.0),
                }
            }
        }
    }

    impl Drop for WindowsGpuSampler {
        fn drop(&mut self) {
            unsafe {
                (self.close_fn)(self.query);
            }
        }
    }
}

pub struct GpuSampler {
    #[cfg(target_os = "windows")]
    inner: Option<win_pdh::WindowsGpuSampler>,
}

impl GpuSampler {
    pub fn new(pid: u32) -> Self {
        Self {
            #[cfg(target_os = "windows")]
            inner: win_pdh::WindowsGpuSampler::new(pid),
        }
    }

    pub fn sample(&mut self) -> GpuUsage {
        #[cfg(target_os = "windows")]
        if let Some(ref mut inner) = self.inner {
            return inner.sample();
        }
        GpuUsage::default()
    }
}
