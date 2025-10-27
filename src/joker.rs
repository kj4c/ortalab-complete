use std::ptr;
use std::collections::HashSet;

use log::debug;
use ortalib::{Card, Chips, Edition, Enhancement, Joker, JokerCard, Mult, PokerHand, Rank, Suit, SuitColor};

use crate::scoring::edition_calc_no_poly;
use crate::poker_hands::group_by_suits;

pub fn independent_jokers(jokers: &[JokerCard], hands: &[PokerHand], scored_cards: &Vec<Card>, held_cards: &[Card], mut total_chips: f64, mut total_mult: f64) -> (Chips, Mult) {
    let smeared = jokers.iter().any(|jc| jc.joker == Joker::SmearedJoker);
    for joker in jokers {
        // foil and holographic first
        let mut is_poly = false;
        if let Some(edition) = &joker.edition {
            (total_chips, total_mult) = edition_calc_no_poly(edition, total_chips, total_mult);
            if edition == &Edition::Polychrome {
                is_poly = true;
            }
        }

        match joker.joker {
            Joker::Joker => total_mult += 4.0,
            Joker::JollyJoker if hands.contains(&PokerHand::Pair) => total_mult += 8.0,
            Joker::ZanyJoker if hands.contains(&PokerHand::ThreeOfAKind) => total_mult += 12.0,
            Joker::MadJoker if hands.contains(&PokerHand::TwoPair) => total_mult += 10.0,
            Joker::CrazyJoker if hands.contains(&PokerHand::Straight) => total_mult += 12.0,
            Joker::DrollJoker if hands.contains(&PokerHand::Flush) => total_mult += 10.0,
            Joker::AbstractJoker => total_mult += 3.0 * jokers.len() as f64,
            Joker::Blackboard => {
                let rank_groups = group_by_suits(held_cards);
                let spade_count = rank_groups.get(&Suit::Spades).map_or(0, |cards| cards.len());
                let club_count = rank_groups.get(&Suit::Clubs).map_or(0, |cards| cards.len());

                if (spade_count + club_count) == held_cards.len() {
                    total_mult *= 3.0;
                }
            }
            Joker::FlowerPot => {
                let mut suits_played = HashSet::<Suit>::new();
                let mut red_count = 0;
                let mut black_count = 0;
                let mut wild_count = 0;
                for card in scored_cards {
                    if let Some(enhancement) = card.enhancement {
                        if enhancement == Enhancement::Wild {
                            wild_count += 1;
                            // dont add it to the suits
                            continue;
                        }
                    } 
                    suits_played.insert(card.suit);

                    if card.suit.color() == SuitColor::Red {
                        red_count += 1;
                    } else if card.suit.color() == SuitColor::Black {
                        black_count += 1;
                    }
                }

                if suits_played.len() == 4 || (suits_played.len() + wild_count >= 4) || smeared && (red_count + wild_count >= 2) && (black_count + wild_count >= 2) {
                    total_mult *= 3.0;
                }
            }
            _ => total_mult += 0.0,
        };
        
        let chip_bonus = match joker.joker {
            Joker::SlyJoker if hands.contains(&PokerHand::Pair) => 50.0,
            Joker::WilyJoker if hands.contains(&PokerHand::ThreeOfAKind) => 100.0,
            Joker::CleverJoker if hands.contains(&PokerHand::TwoPair) => 80.0,
            Joker::DeviousJoker if hands.contains(&PokerHand::Straight) => 100.0,
            Joker::CraftyJoker if hands.contains(&PokerHand::Flush) => 80.0,
            _ => 0.0,
        };

        // polychrome next
        if is_poly {
            total_mult *= 1.5;
        }
        
        total_chips += chip_bonus;
    }

    (total_chips, total_mult)
}

pub fn on_held_jokers(jokers: &[JokerCard], held_cards: &[Card], card: &Card, total_chips: f64, mut total_mult: f64) -> (Chips, Mult) {
    for joker in jokers {
        match joker.joker {
            Joker::RaisedFist => {
                let mut lowest_rank = f64::INFINITY;
                let mut lowest_card = None;
                for card in held_cards {
                    if card.rank.rank_value() <= lowest_rank {
                        lowest_rank = card.rank.rank_value();
                        lowest_card = Some(card);
                    }
                }
                if let Some(lowest_card) = lowest_card {
                    if lowest_card == card {
                        debug!("RAISED FIST TRIGGERED FOR {:?}, original {:?}", lowest_card, total_mult);
                        total_mult += 2.0 * lowest_card.rank.rank_value();
                    }
                }
            },
            Joker::Baron => {
                if card.rank == Rank::King {
                    total_mult *= 1.5;
                    debug!("KING BARON RAHH new mult: {:?}", total_mult);
                }
            }
            _ => {}
        };
    }

    (total_chips, total_mult)
}

pub fn on_scored_jokers(jokers: &[JokerCard], card: &Card, played_cards: &[Card], mut total_chips: f64, mut total_mult: f64) -> (Chips, Mult) {
    let mut smeared = false;
    if jokers.iter().any(|jc| jc.joker == Joker::SmearedJoker) {
        smeared = true;
    }

    for joker in jokers {
        match joker.joker {
            Joker::GreedyJoker => {
                if card.suit == Suit::Diamonds || (smeared && card.suit.color() == SuitColor::Red) {
                    total_mult += 3.0 ;
                }
            },
            Joker::LustyJoker => {
                if card.suit == Suit::Hearts || (smeared && card.suit.color() == SuitColor::Red) {
                    total_mult += 3.0;
                }
            }
            Joker::WrathfulJoker => {
                if card.suit == Suit::Spades || (smeared && card.suit.color() == SuitColor::Black) {
                    total_mult += 3.0;
                }
            }
            Joker::GluttonousJoker => {
                if card.suit == Suit::Clubs || (smeared && card.suit.color() == SuitColor::Black) {
                    total_mult += 3.0;
                }
            }
            Joker::Fibonacci => {
                let fibonacci_nums = [Rank::Ace, Rank::Two, Rank::Three, Rank::Five, Rank::Eight];
                if fibonacci_nums.contains(&card.rank) {
                    total_mult += 8.0;
                }
            }
            Joker::ScaryFace => {
                if card.rank.is_face() || jokers.iter().any(|jc| jc.joker == Joker::Pareidolia) {
                    total_chips += 30.0;
                }
            }
            Joker::EvenSteven => {
                if !card.rank.is_face() && card.rank.rank_value() % 2.0 == 0.0 {
                    total_mult += 4.0;
                }
            }
            Joker::OddTodd => {
                if !card.rank.is_face() && card.rank.rank_value() % 2.0 == 1.0 {
                    total_chips += 31.0;
                }
            }
            Joker::Photograph => {
                if jokers.iter().any(|jc| jc.joker == Joker::Pareidolia) {
                    if let Some(first_card) = played_cards.first() {
                        // see if its the exact n not just the same value.
                        if ptr::eq(first_card, card)  {
                            total_mult *= 2.0;
                        }
                    }
                } else if let Some(face_card) = played_cards.iter().find(|card| card.rank.is_face()) {
                    if ptr::eq(face_card, card)  {
                        total_mult *= 2.0;
                    }
                }

            }
            Joker::SmileyFace => {
                if card.rank.is_face() || jokers.iter().any(|jc| jc.joker == Joker::Pareidolia) {
                    total_mult += 5.0;
                }
            }
            _ => {}
        }
    }

    (total_chips, total_mult)
}