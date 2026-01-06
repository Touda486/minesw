mod minesw;

use base64::{Engine, prelude::BASE64_STANDARD};
use wasm_bindgen::prelude::*;
use web_sys::{
    CanvasRenderingContext2d,
    HtmlCanvasElement,
    HtmlImageElement,
};
use std::{cell::RefCell, sync::OnceLock};

use crate::minesw::{GameState, MineSweeper, MineSweeperData, MineswVal, MineswVis};


thread_local! {
    static APP: OnceLock<RefCell<App>> = OnceLock::new();
}

const SAVE_DATA_KEY: &str = "sbria_minesw";

struct App {
    ctx: CanvasRenderingContext2d,
    image: HtmlImageElement,
    minesw: MineSweeper,
}

fn get_local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}
fn save_storage(key: &str, value: &str) {
    if let Some(storage) = get_local_storage() {
        let _ = storage.set_item(key, value);
    }
}
fn load_storage(key: &str) -> Option<String> {
    let storage = get_local_storage()?;
    storage.get(key).ok()?
}

fn encode_minesw(minesw: &MineSweeper) -> String {
    let minesw_data: MineSweeperData = minesw.into();
    let bytes: Vec<u8> = postcard::to_allocvec(&minesw_data).unwrap();
    BASE64_STANDARD.encode(bytes)
}
fn decode_minesw(b64: &str) -> Option<MineSweeper> {
    let bytes = BASE64_STANDARD.decode(b64).ok()?;
    let minesw_data: MineSweeperData = postcard::from_bytes(&bytes).ok()?;
    Some(minesw_data.into())
}

#[wasm_bindgen]
pub fn init_app() {
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();

    let canvas = document
        .get_element_by_id("canvas")
        .unwrap()
        .dyn_into::<HtmlCanvasElement>()
        .unwrap();

    let ctx = canvas
        .get_context("2d")
        .unwrap()
        .unwrap()
        .dyn_into::<CanvasRenderingContext2d>()
        .unwrap();

    let image = HtmlImageElement::new().unwrap();
    image.set_src("minesw.png"); // must be reachable by the browser

    let minesw = load_storage(SAVE_DATA_KEY)
        .and_then(|enc| decode_minesw(&enc))
        .unwrap_or(MineSweeper::new(100, 50, 1000));

    let _ = APP.with(|cell| cell.set(RefCell::new(App {
        ctx,
        image,
        minesw,
    })));
    
}

#[wasm_bindgen]
pub fn render() {
    APP.with(|cell| {
        let app = cell
            .get()
            .unwrap()
            .borrow_mut();

        let ctx = &app.ctx;
        let canvas = ctx.canvas().unwrap();

        let display_width = canvas.client_width() as u32;
        let display_height = canvas.client_height() as u32;

        if canvas.width() != display_width || canvas.height() != display_height {
            canvas.set_width(display_width as u32);
            canvas.set_height(display_height as u32);
        }

        let canvas_w = display_width as f64;
        let canvas_h = display_height as f64;
        ctx.clear_rect(0.0, 0.0, canvas_w, canvas_h);

        let sh = app.image.height() as usize;
        let width_n = app.minesw.get_width_n();
        let height_n = app.minesw.get_height_n();
        
        let ew = canvas_w / width_n as f64;
        let eh = canvas_h / height_n as f64;
        let ex = ew.min(eh).min(20.0);

        for (i, block) in app.minesw.get_blocks().iter().enumerate() {
            let bx = match block.visibility {
                MineswVis::Shown => {
                    match block.value {
                        MineswVal::Num(n) if n < 9 => n as usize,
                        MineswVal::Bomb => 9,
                        MineswVal::Num(_) => panic!(),
                    }
                }
                MineswVis::Flag => 10,
                MineswVis::Hidden => 11,
            };

            let dx = i % width_n;
            let dy = i / width_n;

            let _ = ctx.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                &app.image,
                (sh * bx) as f64, 0.0,
                sh as f64, sh as f64,
                ex * dx as f64, ex * dy as f64,
                ex, ex,
            );
        }
    });
}

#[wasm_bindgen]
pub fn onclick(x: f64, y: f64, button: f64) {
    APP.with(|cell| {
        let mut app = cell
            .get()
            .unwrap()
            .borrow_mut();

        let canvas = app.ctx.canvas().unwrap();
        let canvas_w = canvas.width() as f64;
        let canvas_h = canvas.height() as f64;

        let width_n = app.minesw.get_width_n();
        let height_n = app.minesw.get_height_n();
        
        let w = canvas_w / width_n as f64;
        let h = canvas_h / height_n as f64;
        let px = w.min(h).min(20.0);

        if button == 0.0 {
            app.minesw.on_lclick((x / px) as usize, (y / px) as usize);
        }
        else if button == 2.0 {
            app.minesw.on_rclick((x / px) as usize, (y / px) as usize);
        }
        
        let state = app.minesw.get_state();
        if !matches!(state, GameState::Current) {
            if let Some(storage) = get_local_storage() {
                let _ = storage.remove_item(SAVE_DATA_KEY);
            }
        }
    });
}

#[wasm_bindgen]
pub fn onstart(w: f64, h: f64, b: f64) {
    APP.with(|cell| {
        let mut app = cell
            .get()
            .unwrap()
            .borrow_mut();

        let w = w.min(100.0);
        let h = h.min(50.0);
        app.minesw = MineSweeper::new(w as usize, h as usize, b as usize);
    });
}

#[wasm_bindgen]
pub fn save_state() {
    APP.with(|cell| {
        let app = cell
            .get()
            .unwrap()
            .borrow_mut();

        let state = app.minesw.get_state();
        if matches!(state, GameState::Current) {
            let enc = encode_minesw(&app.minesw);
            save_storage(SAVE_DATA_KEY, &enc);
        }
    })
}

