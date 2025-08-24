#![no_std]
#![no_main]

use core::panic::PanicInfo;

// We'll print this to the VGA text buffer at 0xb8000
static HELLO: &[u8] = b"Hello, OS World!";

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // VGA text buffer starts at physical address 0xb8000.
    // Each character cell is two bytes: [ASCII code][attribute]
    let vga_buffer = 0xb8000 as *mut u8;

    for (i, &b) in HELLO.iter().enumerate() {
        unsafe {
            *vga_buffer.add(i * 2) = b;      // character byte
            *vga_buffer.add(i * 2 + 1) = 0x0f; // attribute byte: white on black
        }
    }

    // Halt the CPU in a loop so QEMU doesn't exit immediately
    loop {
        // Use the x86_64 crate to issue the HLT instruction (saves CPU while idle)
        x86_64::instructions::hlt();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    // In panic, just halt the CPU in a loop.
    loop {
        x86_64::instructions::hlt();
    }
}
