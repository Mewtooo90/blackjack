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
use crate::ui::grid::draw_grid;
use crate::ui::label::Label;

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
    let mut items = vec!["Item 1".to_string(), "Item 2".to_string()];
    let mut list_player = ListView::new(&items, 200.0, 150.0, 50);

    let mut items = vec!["Item 1".to_string(), "Item 2".to_string()];
    let mut list_house = ListView::new(&items, 400.0, 150.0, 50);

    let btn_exit =     TextButton::new(675.0, 25.0, 100.0, 100.0, "X", RED, RED, 30);

    let mut btn_deal = TextButton::new(100.0, 600.0, 200.0, 60.0, "Deal", BLUE, DARKBLUE, 30);

     let btn_hit =     TextButton::new(300.0, 660.0, 200.0, 60.0, "Hit", BLUE, DARKBLUE, 30);

     let btn_stand =   TextButton::new(300.0, 600.0, 200.0, 60.0, "Stand", BLUE, DARKBLUE, 30);
    
     let btn_restart = TextButton::new(500.0, 600.0, 200.0, 60.0, "restart", BLUE, DARKBLUE, 30);

     let btn_bet =     TextButton::new(100.0, 660.0, 200.0, 60.0, "Bet", BLUE, DARKBLUE, 30);
     
     


     let mut lbl_money = Label::new("Money:", 50.0, 100.0, 20);
     lbl_money.with_border(BLACK, 2.0);

    let mut lbl_player = Label::new("Player", 400.0, 100.0, 40);
    lbl_player.with_border(BLACK, 2.0);

    let mut lbl_house = Label::new("House", 200.0, 100.0, 40);
     lbl_house.with_border(BLACK, 2.0);

    rand::srand(date::now() as u64);


     let mut player_cards: Vec<i32> = Vec::new();
     let mut house_cards: Vec<i32> = Vec::new();




    


    loop {
        clear_background(DARKGREEN);
       draw_grid(50.0, BLACK);
       if btn_exit.click() {
        break;
       }

     if btn_deal.click() {
    player_cards.clear();
    house_cards.clear();

    let mut player_items = Vec::new();
    let mut house_items = Vec::new();

    for _ in 0..2 {
        let player_card = rand::gen_range(1, 10);
        let house_card = rand::gen_range(1, 10);

        player_cards.push(player_card);
        house_cards.push(house_card);

        player_items.push(player_card.to_string());
        house_items.push(house_card.to_string());
        btn_deal.enabled = false;
    }

    list_player = ListView::new(&player_items, 400.0, 150.0, 50);
    list_house = ListView::new(&house_items, 200.0, 150.0, 50);
}


      

      if btn_hit.click() && !player_cards.is_empty() {
    let new_card = rand::gen_range(1, 10);
    player_cards.push(new_card);

    let mut player_items = Vec::new();
    for card in &player_cards {
        player_items.push(card.to_string());
    }

    list_player = ListView::new(&player_items, 400.0, 150.0, 50);
}

      if btn_stand.click() {

      }

     if btn_restart.click() {
        list_house.clear();
        list_player.clear();
        btn_deal.enabled = true;
        btn_stand.enabled = true;
    

     }
    
    if btn_bet.click() {
    }

     lbl_house.draw();
     lbl_money.draw();
     lbl_player.draw();

        list_player.draw();
        list_house.draw();
        

        next_frame().await;
    }
    
}
