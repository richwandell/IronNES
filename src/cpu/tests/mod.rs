

mod flags;
mod math;
mod instructions;

macro_rules! create_devices {
    ($cpu:ident) => {
        let (cpu_ref, _state_ref) = crate::create_system();
        let mut $cpu = cpu_ref.borrow_mut();
    };
}

pub(crate) use create_devices;


