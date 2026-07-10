use rand::seq::SliceRandom;

#[derive(Debug, Clone, PartialEq)]
enum Card {
    Number(Color, u8),
    Action(Color, ActionType),
    WildDos,
    WildPlayTwo,
}

#[derive(Debug, Clone, PartialEq)]
enum Color {
    Red,
    Blue,
    Green,
    Yellow,
}

#[derive(Debug, Clone, PartialEq)]
enum ActionType {
    Skip,
    Reverse,
    DrawTwo,
}

#[derive(Debug, Clone, PartialEq)]
struct Player {
    pub cards: Vec<Card>,
}

#[derive(Debug, Clone, PartialEq)]
enum Event {
    SinglesMatch,
    DoubleMatch,
    SingleColorMatch,
    DoubleColorMatch,
    Skip,
    Reverse,
    DrawTow,
}

#[derive(Debug)]
struct GameState {
    pub players: Vec<Player>,
    pub scores: Vec<u8>,
    pub deck: Vec<Card>,
    pub center_row: Vec<Card>,
    pub discard_pile: Vec<Card>,
    pub current_turn: usize,
    pub direction: PlayerDirection,
    pub round: u8,
    pub event: Vec<Event>,
}

#[derive(Debug)]
pub enum PlayerDirection {
    Clockwise,
    CounterClockwise,
}

#[derive(Debug)]
pub struct ValidCard {
    pub hand_indices: Vec<usize>,
    pub center_index: usize,
}

impl GameState {
    pub fn new(player_count: usize) -> Self {
        let mut players = Vec::new();
        for _ in 0..player_count {
            players.push(Player { cards: Vec::new() });
        }

        Self {
            players,
            scores: vec![0; player_count],
            deck: Vec::new(),
            center_row: Vec::new(),
            discard_pile: Vec::new(),
            current_turn: 0,
            direction: PlayerDirection::Clockwise,
            round: 0,
            event: Vec::new(),
        }
    }
    pub fn start_game(&mut self, deck: Vec<Card>) {
        self.deck = deck;
        for player in self.players.iter_mut() {
            for _ in 0..7 {
                if let Some(card) = self.deck.pop() {
                    player.cards.push(card);
                }
            }
        }
        // set tow card center
        while self.center_row.len() < 2 {
            if let Some(card) = self.deck.pop() {
                match card.get_number() {
                    Some(_number) => self.center_row.push(card),
                    None => self.discard_pile.push(card),
                }
            } else {
                break;
            }
        }
    }
    pub fn calc_valid_card(&self) -> Vec<ValidCard> {
        let player = &self.players[self.current_turn];
        let mut valid_cards = Vec::new();
        // center card
        for (center_idx, center_card) in self.center_row.iter().enumerate() {
            if let Some(center_number) = center_card.get_number() {
                // hand card roop
                for (h_idx, card) in player.cards.iter().enumerate() {
                    // is card has number
                    if let Some(card_number) = card.get_number() {
                        // is card number match centercard
                        if card_number == center_number {
                            valid_cards.push(ValidCard {
                                hand_indices: vec![h_idx],
                                center_index: center_idx,
                            });
                        } else {
                            //check other match
                        }
                    } else {
                        // function card
                    }
                }
            } else {
            }
        }
        valid_cards
    }
    // 受け取ったカードをプレイした結果を計算する
    pub fn play_card(&mut self, cards_index: Vec<usize>, center_index: usize) {
        let center_card = &self.center_row[center_index];
        let mut number = 0;
        for card_index in cards_index {
            let card = &self.players[self.current_turn].cards[card_index];
            match card {
                Card::WildDos => {
                    number += 2;
                }
                Card::Number(color, card_number) => {
                    number += card_number;
                }
                Card::Action(color, action_type) => match action_type {
                    ActionType::Skip => {}
                    ActionType::Reverse => {}
                    ActionType::DrawTwo => {}
                },
                Card::WildPlayTwo => {}
            }
        }
    }
}

impl Card {
    pub fn get_number(&self) -> Option<u8> {
        match self {
            Card::Number(_, n) => Some(*n),
            Card::WildDos => Some(2),
            _ => None,
        }
    }
    pub fn create_shuffled_deck() -> Vec<Self> {
        let mut deck = Vec::new();
        let colors = [Color::Red, Color::Blue, Color::Green, Color::Yellow];

        for color in &colors {
            for i in (1..=10).filter(|&i| i != 2) {
                deck.push(Card::Number(color.clone(), i));
                deck.push(Card::Number(color.clone(), i));
            }
            for _ in 0..2 {
                deck.push(Card::Action(color.clone(), ActionType::Skip));
                deck.push(Card::Action(color.clone(), ActionType::Reverse));
                deck.push(Card::Action(color.clone(), ActionType::DrawTwo));
            }
        }

        for _ in 0..8 {
            deck.push(Card::WildDos);
        }
        for _ in 0..8 {
            deck.push(Card::WildPlayTwo);
        }

        let mut rng = rand::rng();

        deck.shuffle(&mut rng);
        deck
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deck_size() {
        let deck = Card::create_shuffled_deck();
        println!("length = {}", deck.len());
        assert_eq!(deck.len(), 112);
    }

    #[test]
    fn test_display_game_state() {
        let mut game = GameState::new(3);
        game.start_game(Card::create_shuffled_deck());
        println!("Center Row: {:?}", game.center_row);
        for player in game.players.iter() {
            println!("players hand: {:?}", player.cards);
        }
        println!("Remaining Deck: {} cards", game.deck.len());
        println!("discarded: {} cards", game.discard_pile.len());
    }

    #[test]
    fn test_play_number_card() {
        // make deck
        let mut game = GameState::new(2);
        game.start_game(Card::create_shuffled_deck());
        // print center card
        println!("Center Row is:{:?}", game.center_row);
        // print play card

        // print result
    }
}
