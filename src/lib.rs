use std::cell::RefCell;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::console::log_1;
use web_sys::{CanvasRenderingContext2d, Document, Element, HtmlCanvasElement, Performance};

mod sprites;
use gloo_timers::future::TimeoutFuture;
use sprites::Sprites;

mod state;
use state::State;

use crate::state::Event;

thread_local! {
    static EVENTS: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
}

const CAT_ELEMENT_ID: &str = "cat-tutor-root";
const SPRITE_SIZE: u32 = 32;

#[wasm_bindgen(start)]
fn on_init() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub async fn run(sprite_dir_path: &str) -> Result<(), JsValue> {
    create_overlay(sprite_dir_path).await
}

#[wasm_bindgen]
pub fn process_event(raw_event: &str) -> Result<(), JsValue> {
    let event = Event::parse(raw_event)?;
    EVENTS.with_borrow_mut(|v| v.push(event));

    Ok(())
}

fn log(msg: &str) {
    let formatted_msg = JsValue::from_str(&format!("[cat-tutor] {msg}"));
    log_1(&formatted_msg);
}

fn handle_registered_events(state: &mut State, performance: &Performance) {
    let batch: Vec<Event> = EVENTS.with_borrow_mut(|events| {
        let range = ..;
        events.drain(range).collect()
    });

    for event in batch {
        state.handle(event, performance.now());
    }
}

async fn create_overlay(sprite_dir_path: &str) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("Failed to get window.")?;
    let document = window.document().ok_or("Failed to get document")?;
    let body = document.body().ok_or("Failed to get body from document.")?;

    if document.get_element_by_id(CAT_ELEMENT_ID).is_some() {
        log("overlay already exists,skipping");
        return Ok(());
    }

    let div_element = create_div(&document)?;
    let (canvas, rendering_ctx) = create_canvas(&document)?;

    div_element.append_child(&canvas)?;
    body.append_child(&div_element)?;

    let sprites = Sprites::new(sprite_dir_path).await?;
    let performance = window.performance().ok_or("no perfomance")?;
    let mut state = State::new(performance.now());
    loop {
        handle_registered_events(&mut state, &performance);
        let frame = state.frame(performance.now());
        let image = sprites.get(frame);
        rendering_ctx.clear_rect(0., 0., f64::from(SPRITE_SIZE), f64::from(SPRITE_SIZE));
        rendering_ctx.draw_image_with_html_image_element(image, 0., 0.)?;

        TimeoutFuture::new(1_000).await;
    }
}

fn create_div(document: &Document) -> Result<Element, JsValue> {
    let div_element = document.create_element("div")?;
    div_element.set_id(CAT_ELEMENT_ID);
    Ok(div_element)
}

fn create_canvas(
    document: &Document,
) -> Result<(HtmlCanvasElement, CanvasRenderingContext2d), JsValue> {
    let canvas_element = document.create_element("canvas")?;
    let canvas = canvas_element
        .dyn_into::<HtmlCanvasElement>()
        .map_err(|_| "created element is not a canvas")?;

    canvas.set_width(SPRITE_SIZE);
    canvas.set_height(SPRITE_SIZE);
    let ctx = canvas
        .get_context("2d")?
        .ok_or("Failed to get context.")?
        .dyn_into::<CanvasRenderingContext2d>()
        .map_err(|_| "Canvas context is not 2d")?;

    Ok((canvas, ctx))
}
