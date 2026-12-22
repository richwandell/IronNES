use std::cell::RefCell;
use std::rc::Rc;
use glutin_window::OpenGL;
use graphics::{clear};
use opengl_graphics::{GlGraphics, Texture};
use piston::{Button, Key, PressEvent, ReleaseEvent, UpdateEvent, WindowSettings};
use piston::event_loop::{Events, EventSettings};
use piston::input::{RenderArgs, RenderEvent};
use crate::display::display::{Game, get_scaled_context, NesSystem, pixel_texture_settings};
use crate::display::draw_pixels::draw_pixels;
use crate::{Cpu, State};
use crate::controller;
use crate::{reset, system_clock};

// Player one's keyboard layout
fn pad_button(key: Key) -> Option<controller::Button> {
    match key {
        Key::X => Some(controller::Button::A),
        Key::Z => Some(controller::Button::B),
        Key::RShift => Some(controller::Button::Select),
        Key::Return => Some(controller::Button::Start),
        Key::Up => Some(controller::Button::Up),
        Key::Down => Some(controller::Button::Down),
        Key::Left => Some(controller::Button::Left),
        Key::Right => Some(controller::Button::Right),
        _ => None,
    }
}

impl NesSystem {
    pub fn new(
        state: Rc<RefCell<State>>,
        cpu: Rc<RefCell<Cpu>>,
        width: u32,
        height: u32,
        extra_width: u32
    ) -> NesSystem {

        let opengl = OpenGL::V3_2;

        let window = WindowSettings::new("IronNES", [width * 3 + extra_width, height * 3])
            .graphics_api(opengl)
            .exit_on_esc(true)
            .build()
            .unwrap();

        let gl  = GlGraphics::new(opengl);

        NesSystem {
            window,
            gl,
            state,
            cpu
        }
    }

    fn render(&mut self, args: RenderArgs, texture: &mut Texture) {
        let state = self.state.as_ref().borrow();

        self.gl.draw(args.viewport(), |c, gl| {
            //Clear the screen
            clear([0.0, 0.0, 0.0, 1.0], gl);

            let context = get_scaled_context(c);

            draw_pixels(&*state, texture, context, gl);
        });
    }

    fn set_button(&mut self, key: Key, pressed: bool) {
        if let Some(button) = pad_button(key) {
            self.state.borrow_mut().controllers[0].set_button(button, pressed);
        }
    }
}

impl Game for NesSystem {
    fn start(&mut self){
        // One update per NES frame
        let mut events = Events::new(EventSettings {
            max_fps: 60,
            ups: 60,
            swap_buffers: true,
            bench_mode: false,
            lazy: false,
            ups_reset: 2,
        });
        let mut texture = Texture::from_image(&self.state.borrow().ppu.screen, &pixel_texture_settings());
        // Main loop
        let mut running = true;
        while let Some(e) = events.next(&mut self.window) {
            if let Some(Button::Keyboard(key)) = e.press_args() {
                match key {
                    Key::P => running = !running,
                    Key::R => reset(&mut self.cpu.borrow_mut()),
                    _ => self.set_button(key, true),
                }
            }

            if let Some(Button::Keyboard(key)) = e.release_args() {
                self.set_button(key, false);
            }

            if let Some(args) = e.render_args() {
                self.render(args, &mut texture);
            }

            if let Some(_args) = e.update_args() {
                if running {
                    let _ = system_clock(&mut self.cpu.borrow_mut());
                }
            }
        }
    }
}
