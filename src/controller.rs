/// Buttons in the order the console shifts them out
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    A,
    B,
    Select,
    Start,
    Up,
    Down,
    Left,
    Right,
}

#[derive(Default)]
pub struct Controller {
    buttons: u8,
    shift: u8,
    strobe: bool,
}

impl Controller {
    pub fn set_button(&mut self, button: Button, pressed: bool) {
        let mask = 1 << button as u8;
        if pressed {
            self.buttons |= mask;
        } else {
            self.buttons &= !mask;
        }
    }

    pub(crate) fn write(&mut self, data: u8) {
        self.strobe = data & 0x01 != 0;
        if self.strobe {
            self.shift = self.buttons;
        }
    }

    pub(crate) fn read(&mut self) -> u8 {
        if self.strobe {
            return 0x40 | (self.buttons & 0x01);
        }
        let bit = self.shift & 0x01;
        self.shift = (self.shift >> 1) | 0x80;
        0x40 | bit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_shift_out_in_order() {
        let mut pad = Controller::default();
        pad.set_button(Button::A, true);
        pad.set_button(Button::Start, true);
        pad.write(1);
        pad.write(0);

        let bits: Vec<u8> = (0..10).map(|_| pad.read() & 1).collect();
        assert_eq!(bits, vec![1, 0, 0, 1, 0, 0, 0, 0, 1, 1]);
    }
}
