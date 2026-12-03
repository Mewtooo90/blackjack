/*
By: <Layne Snaith>
Date: 2026-12-02
Program Details: <A very simple blackjack game written in Rust using the macroquad library.>
*/

mod ui;
mod utils;
use crate::ui::listview::ListView;
use crate::ui::text_button::TextButton;
use macroquad::prelude::*;
use miniquad::date;
/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "blackjack".to_string(),
        window_width: 1000,
        window_height: 1000,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let items = vec!["Item 1".to_string(), "Item 2".to_string()];
    let mut list_player = ListView::new(&items, 100.0, 100.0, 20);

    let items = vec!["Item 1".to_string(), "Item 2".to_string()];
    let mut list_house = ListView::new(&items, 200.0, 100.0, 20);

    let btn_exit = TextButton::new(875.0, 25.0, 100.0, 100.0, "X", RED, RED, 30);

    let btn_deal = TextButton::new(100.0, 200.0, 200.0, 60.0, "Deal", BLUE, GREEN, 30);

     let btn_hit = TextButton::new(100.0, 200.0, 200.0, 60.0, "Hit", BLUE, GREEN, 30);

     let btn_stand = TextButton::new(400.0, 200.0, 200.0, 60.0, "Stand", BLUE, GREEN, 30);
    
    
    rand::srand(date::now() as u64);

    loop {
        clear_background(DARKGREEN);
       
       if btn_exit.click() {
        break;
       }

      
      if btn_deal.click() {
      }

      if btn_hit.click() {}

      if btn_stand.click() {}




        list_player.draw();
        list_house.draw();
        

        next_frame().await;
    }
}
