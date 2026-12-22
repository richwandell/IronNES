use graphics::{Context, Image};
use opengl_graphics::{GlGraphics, Texture};
use crate::{State};


pub(crate) fn draw_pixels(state: &State, texture: &mut Texture, context: Context, gl: &mut GlGraphics) {
    texture.update(&state.ppu.screen);
    Image::new().draw(texture, &context.draw_state, context.transform, gl);
}
