/*
By: <Layne Snaith>
Date: 2026-12-02
Program Details: <A very simple blackjack game written in Rust using the macroquad library.>
*/

mod ui;
mod utils;
use crate::ui::grid::draw_grid;
use crate::ui::label::Label;
use crate::ui::listview::ListView;
use crate::ui::text_button::TextButton;
use macroquad::prelude::*;
use miniquad::date;
use crate::ui::text_input::TextInput;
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
    let  items = vec!["".to_string(), "".to_string()];
    let mut list_player = ListView::new(&items, 200.0, 150.0, 50);

    let  items = vec!["".to_string(), "".to_string()];
    let mut list_house = ListView::new(&items, 400.0, 150.0, 50);

    let btn_exit = TextButton::new(675.0, 25.0, 100.0, 100.0, "X", RED, RED, 30);

    let mut btn_deal = TextButton::new(100.0, 600.0, 200.0, 60.0, "Deal", BLUE, DARKBLUE, 30);

    let mut btn_hit = TextButton::new(300.0, 660.0, 200.0, 60.0, "Hit", BLUE, DARKBLUE, 30);

    let mut btn_stand = TextButton::new(300.0, 600.0, 200.0, 60.0, "Stand", BLUE, DARKBLUE, 30);

    let mut btn_restart = TextButton::new(500.0, 600.0, 200.0, 60.0, "restart", BLUE, DARKBLUE, 30);

    let mut btn_bet = TextButton::new(100.0, 660.0, 200.0, 60.0, "Bet", BLUE, DARKBLUE, 30);

    let mut lbl_win = Label::new("winner:", 50.0, 100.0, 30);
    lbl_win.with_border(BLACK, 2.0);

    let mut lbl_player = Label::new("Player", 400.0, 100.0, 40);
    lbl_player.with_border(BLACK, 2.0);

    let mut lbl_house = Label::new("House", 200.0, 100.0, 40);
    lbl_house.with_border(BLACK, 2.0);


    let mut lbl_money = Label::new("money: 100$", 300.0, 600.0, 40);
    lbl_house.with_border(BLACK, 2.0);
    rand::srand(date::now() as u64);

    let mut txt_input = TextInput::new(100.0, 715.0, 300.0, 40.0, 25.0);
    txt_input.set_text("bet amount");
    txt_input.set_allowed_chars("1234567890");

    let mut player_cards: Vec<i32> = Vec::new();
    let mut house_cards: Vec<i32> = Vec::new();

    let mut money = 100;
    let mut bet = 0;

    let mut player_items: Vec<String> = Vec::new();
    let mut house_items: Vec<String> = Vec::new();
    btn_restart.enabled = false;
    loop {
        clear_background(DARKGREEN);
        //draw_grid(50.0, BLACK);
        if btn_exit.click() {
            break;
        }

        
         lbl_money.set_text(&format!("Money: ${}", money));
        let player_total: i32 = player_cards.iter().sum();
let house_total: i32 = house_cards.iter().sum();

lbl_player.set_text(&format!("Player: {}", player_total));
lbl_house.set_text(&format!("House: {}", house_total));



if btn_deal.click() {

 let bet: i32 = txt_input.get_text().trim().parse().unwrap_or(0);
    if money >= bet {
        money -= bet;

        player_cards.clear();
        house_cards.clear();

        for _ in 0..2 {
            let player_card = rand::gen_range(1, 10);
            player_cards.push(player_card);
            player_items.push(player_card.to_string());
        }

        for _dealer in 0..1 {
            let dealer_card = rand::gen_range(1, 10);
            house_cards.push(dealer_card);
            house_items.push(dealer_card.to_string());

            list_player = ListView::new(&player_items, 400.0, 150.0, 50);
            list_house = ListView::new(&house_items, 200.0, 150.0, 50);
            list_house.add_item("[]");
        }

        btn_deal.enabled = false;

    } else {
        lbl_win.set_text("Not enough money");
    }
    txt_input.set_enabled(false);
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

    for _ in 0..1 {
        let dealer_card = rand::gen_range(1, 10);
        house_cards.push(dealer_card);
        house_items.push(dealer_card.to_string());

        list_house = ListView::new(&house_items, 200.0, 150.0, 50);
    }

    let house_total: i32 = house_cards.iter().sum();

    if player_total > house_total {
        lbl_win.set_text("Player wins!");
        let bet: i32 = txt_input.get_text().trim().parse().unwrap_or(0);
        money += bet * 2;
           btn_hit.enabled = false;
            btn_bet.enabled = false;
            btn_deal.enabled = false;
            btn_stand.enabled = false;
            btn_restart.enabled = true;
    }
    if house_total > player_total {
        lbl_win.set_text("House wins!");
           btn_hit.enabled = false;
            btn_bet.enabled = false;
            btn_deal.enabled = false;
            btn_stand.enabled = false;
            btn_restart.enabled = true;
    }
    if house_total == player_total {
        lbl_win.set_text("Draw!");
        let bet: i32 = txt_input.get_text().trim().parse().unwrap_or(0);
        money += bet;
           btn_hit.enabled = false;
            btn_bet.enabled = false;
            btn_deal.enabled = false;
            btn_stand.enabled = false;
            btn_restart.enabled = true;
    }

    btn_stand.enabled = false;

        }
        if btn_restart.click() {
            list_house.clear();
            list_player.clear();
            player_items.clear();
            house_items.clear();
            btn_hit.enabled = true;
            btn_bet.enabled = true;
            btn_deal.enabled = true;
            btn_stand.enabled = true;
            btn_restart.enabled = false;
           house_cards.clear();
           player_cards.clear();
            lbl_win.set_text("winner:");
        }

        if player_total > 21 {
            lbl_win.set_text("House wins!");
            btn_hit.enabled = false;
            btn_bet.enabled = false;
            btn_deal.enabled = false;
            btn_stand.enabled = false;
            btn_restart.enabled = true;
        }
        if house_total > 21 {
            lbl_win.set_text("Player wins!");
             let bet: i32 = txt_input.get_text().trim().parse().unwrap_or(0);
             money += bet * 2;
            btn_hit.enabled = false;
            btn_bet.enabled = false;
            btn_deal.enabled = false;
            btn_stand.enabled = false;
            btn_restart.enabled = true;
        }

        if btn_bet.click() {
            let bet: i32 = txt_input.get_text().trim().parse().unwrap_or(0);

        }

        lbl_house.draw();
        lbl_win.draw();
        lbl_player.draw();

        list_player.draw();
        list_house.draw();
        lbl_house.draw();
        lbl_player.draw();
        lbl_win.draw();
        lbl_money.draw();
       txt_input.draw();
        next_frame().await;
    }
}
