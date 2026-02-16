use windows::Win32::{
    Foundation::*,
    System::{Diagnostics::{Debug::{ReadProcessMemory, WriteProcessMemory}, ToolHelp::*}, Threading::{OpenProcess, PROCESS_ALL_ACCESS}},
};
use std::{
    ffi::{CStr, c_void}, mem::size_of
};
use crate::offsets;

#[derive(Debug)]
pub struct Memory {
    pub handle: isize,
    pub pid: u32,
    pub base_address: u64,
}
unsafe impl Sync for Memory {}
impl Memory {
    pub fn new() -> Self {
        Memory {
            handle: 0,
            pid: 0,
            base_address: 0,
        }
    }

    pub fn set_pid(&mut self, proc_name: &str) {
        let mut pe32: PROCESSENTRY32 = PROCESSENTRY32::default();
        
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snapshot.as_ref().unwrap() == &INVALID_HANDLE_VALUE {
                return
            }

            pe32.dwSize = size_of::<PROCESSENTRY32>() as u32;

            if !(Process32First(*snapshot.as_ref().unwrap(), &mut pe32).is_ok()) {
                let _ = CloseHandle(snapshot.expect("Process32First failed"));
                return
            }

            while Process32Next(*snapshot.as_ref().unwrap(), &mut pe32).is_ok() {
                let exe_name = CStr::from_ptr(pe32.szExeFile.as_ptr() as *const i8);

                if exe_name.to_bytes() == proc_name.as_bytes() {
                    self.pid = pe32.th32ProcessID;
                    break;
                }
            }

            let _ = CloseHandle(*snapshot.as_ref().unwrap());
        }
    }

    pub fn update_handle(&mut self) {
        unsafe {
            self.handle = OpenProcess(PROCESS_ALL_ACCESS, false, self.pid)
                .unwrap_or_else(|e| {
                    panic!("OpenProcess failed for pid {}: {:?}", self.pid, e)
                }).0 as isize;
        }
    }

    pub fn update_base_address(&mut self) {
        let mut me32: MODULEENTRY32 = MODULEENTRY32::default();

        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, self.pid);

            if snapshot.as_ref().unwrap() == &INVALID_HANDLE_VALUE {
                return
            }

            me32.dwSize = std::mem::size_of::<MODULEENTRY32>() as u32;

            if Module32First(*snapshot.as_ref().unwrap(), &mut me32 as *mut MODULEENTRY32).is_ok() {
                self.base_address = me32.modBaseAddr as u64;
            }

            let _ = CloseHandle(snapshot.unwrap());
        }
    }

    pub fn read<T: Copy>(&self, addr: u64) -> Option<T> {
        unsafe {
            let mut buf: T = std::mem::zeroed();
            let mut bytes_read: usize = 0;
            
            let ok = ReadProcessMemory(
                HANDLE(self.handle as *mut c_void),
                addr as *const c_void,
                &mut buf as *mut _ as *mut c_void,
                std::mem::size_of::<T>(),
                Some(&mut bytes_read)
            ).is_ok();

            if ok && bytes_read == std::mem::size_of::<T>() {
                Some(buf)
            } else {
                None
            }
        }
    }

    pub fn read_string(&self, addr: u64) -> Option<String> {
        let string_len: Option<i32> = self.read::<i32>(addr + offsets::misc::STRING_LENGTH);
        let string_addr: u64 = if string_len.unwrap() >= 16 {
            self.read::<u64>(addr).unwrap()
        } else { addr };

        let mut bytes = Vec::new();

        for i in 0..256 {
            let b = self.read::<u8>(string_addr + i as u64).unwrap();
            if b == 0 {
                break;
            }
            bytes.push(b);
        };

        Some(String::from_utf8(bytes).expect("Failed to convert string from utf-8"))
    }

    pub fn write<T: Copy>(&self, addr: u64, value: T) {
        unsafe {
            let _ = WriteProcessMemory(
                HANDLE(self.handle as *mut c_void),
                addr as *const c_void,
                &value as *const _ as *const c_void,
                std::mem::size_of::<T>(),
                None
            );
        }
    }
}
impl Drop for Memory {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(HANDLE(self.handle as *mut c_void));
        }
    }
}