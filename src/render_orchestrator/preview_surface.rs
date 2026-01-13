#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{Clamped, JsCast, JsValue};
#[cfg(target_arch = "wasm32")]
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

/// Persistent per-size canvas surface for progressive previews.
#[cfg(target_arch = "wasm32")]
#[derive(Clone)]
pub struct PreviewSurface {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    width: u32,
    height: u32,
    req_id: u64,
}

#[cfg(target_arch = "wasm32")]
impl PreviewSurface {
    pub fn new() -> Option<Self> {
        let doc = web_sys::window()?.document()?;
        let canvas: HtmlCanvasElement = doc.create_element("canvas").ok()?.dyn_into().ok()?;
        let ctx = canvas.get_context("2d").ok()??.dyn_into::<CanvasRenderingContext2d>().ok()?;
        Some(Self { canvas, ctx, width: 0, height: 0, req_id: 0 })
    }

    pub fn canvas(&self) -> HtmlCanvasElement {
        self.canvas.clone()
    }

    pub fn mark_req(&mut self, req_id: u64) {
        self.req_id = req_id;
    }

    pub fn ensure_size(&mut self, width: u32, height: u32) {
        if self.width != width || self.height != height {
            self.width = width.max(1);
            self.height = height.max(1);
            self.canvas.set_width(self.width);
            self.canvas.set_height(self.height);
            self.clear();
        }
    }

    pub fn clear(&self) {
        self.ctx.clear_rect(0.0, 0.0, self.width as f64, self.height as f64);
    }

    pub fn blit_rgba(&mut self, req_id: u64, width: u32, height: u32, rgba: &[u8]) -> Result<(), JsValue> {
        if req_id != self.req_id {
            return Ok(());
        }
        self.ensure_size(width, height);
        let data = ImageData::new_with_u8_clamped_array_and_sh(Clamped(rgba), width, height)?;
        self.ctx.put_image_data(&data, 0.0, 0.0)
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
pub struct PreviewSurface;

#[cfg(not(target_arch = "wasm32"))]
impl PreviewSurface {
    pub fn new() -> Option<Self> {
        None
    }
    pub fn canvas(&self) {}
    pub fn mark_req(&mut self, _req_id: u64) {}
    pub fn ensure_size(&mut self, _width: u32, _height: u32) {}
    pub fn clear(&self) {}
    pub fn blit_rgba(&mut self, _req_id: u64, _width: u32, _height: u32, _rgba: &[u8]) -> Result<(), ()> {
        Ok(())
    }
}
