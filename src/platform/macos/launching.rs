use std::sync::{Arc, Mutex};

use block2::RcBlock;
use objc2_app_kit::{NSEvent, NSEventMask, NSEventModifierFlags, NSEventType};

use crate::app::{Message, tile::ExtSender};
use crate::platform::shortcut::Shortcut;

pub fn global_handler(sender: ExtSender) {
    local_handler(sender.clone());
    let mask = NSEventMask::KeyDown | NSEventMask::FlagsChanged;
    let sender = Arc::new(Mutex::new(sender.0.clone()));

    let block = RcBlock::new({
        move |event: std::ptr::NonNull<NSEvent>| {
            let event = unsafe { event.as_ref() };
            let event_type = event.r#type();

            let key_code = event.keyCode();
            let mods = event.modifierFlags()
                & (NSEventModifierFlags::Command
                    | NSEventModifierFlags::Option
                    | NSEventModifierFlags::Control
                    | NSEventModifierFlags::Function
                    | NSEventModifierFlags::CapsLock
                    | NSEventModifierFlags::Shift);

            let shortcut = match event_type {
                NSEventType::KeyDown => Shortcut {
                    key_code: Some(key_code),
                    mods: if mods.0 != 0 { Some(mods.0) } else { None },
                },
                NSEventType::FlagsChanged => Shortcut {
                    key_code: None,
                    mods: if mods.0 != 0 { Some(mods.0) } else { None },
                },
                _ => return,
            };

            let mut s = sender.lock().unwrap();
            let _ = s.try_send(Message::KeyPressed(shortcut));
        }
    });

    NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &block);
}

pub fn local_handler(sender: ExtSender) {
    let mask = NSEventMask::KeyDown | NSEventMask::FlagsChanged;
    let sender = Arc::new(Mutex::new(sender.0.clone()));

    let block = RcBlock::new({
        move |event: std::ptr::NonNull<NSEvent>| -> *mut NSEvent {
            let event_ref = unsafe { event.as_ref() };
            let event_type = event_ref.r#type();

            let key_code = event_ref.keyCode();
            let mods = event_ref.modifierFlags()
                & (NSEventModifierFlags::Command
                    | NSEventModifierFlags::Option
                    | NSEventModifierFlags::Control
                    | NSEventModifierFlags::Function
                    | NSEventModifierFlags::CapsLock
                    | NSEventModifierFlags::Shift);

            let shortcut = match event_type {
                NSEventType::KeyDown => Shortcut {
                    key_code: Some(key_code),
                    mods: if mods.0 != 0 { Some(mods.0) } else { None },
                },
                NSEventType::FlagsChanged => Shortcut {
                    key_code: None,
                    mods: if mods.0 != 0 { Some(mods.0) } else { None },
                },
                _ => return event.as_ptr(), // pass through unhandled events
            };

            let mut s = sender.lock().unwrap();
            let _ = s.try_send(Message::KeyPressed(shortcut));

            event.as_ptr()
        }
    });

    unsafe {
        NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &block);
    }
}
