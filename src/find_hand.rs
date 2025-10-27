use ortalib::{Card, JokerCard, PokerHand};

use crate::poker_hands::*;

pub fn find_all_hands_with_cards(cards: &[Card], jokers: &[JokerCard]) -> (PokerHand, Vec<PokerHand>, Vec<Card>) {
    let mut hands_found: Vec<PokerHand> = Vec::new();
    let mut best_hand = PokerHand::HighCard;
    let mut best_hand_cards: Vec<Card> = Vec::new();

    if let Some(flush_five_cards) = is_flush_five(cards, jokers) {
        hands_found.push(PokerHand::FlushFive);
        if best_hand < PokerHand::FlushFive {
            best_hand = PokerHand::FlushFive;
            best_hand_cards = flush_five_cards;
        }
    }

    if let Some(five_of_a_kind_cards) = is_five_of_a_kind(cards) {
        hands_found.push(PokerHand::FiveOfAKind);
        if best_hand < PokerHand::FiveOfAKind {
            best_hand = PokerHand::FiveOfAKind;
            best_hand_cards = five_of_a_kind_cards;
        }
    }

    if let Some(flush_house_cards) = is_flush_house(cards, jokers) {
        hands_found.push(PokerHand::FlushHouse);
        if best_hand < PokerHand::FlushHouse {
            best_hand = PokerHand::FlushHouse;
            best_hand_cards = flush_house_cards;
        }
    }

    if let Some(straight_flush_cards) = is_straight_flush(cards, jokers) {
        hands_found.push(PokerHand::StraightFlush);
        if best_hand < PokerHand::StraightFlush {
            best_hand = PokerHand::StraightFlush;
            best_hand_cards = straight_flush_cards;
        }
    }

    if let Some(four_of_a_kind_cards) = is_four_of_a_kind(cards) {
        hands_found.push(PokerHand::FourOfAKind);
        if best_hand < PokerHand::FourOfAKind {
            best_hand = PokerHand::FourOfAKind;
            best_hand_cards = four_of_a_kind_cards;
        }
    }

    if let Some(full_house_cards) = is_full_house(cards) {
        hands_found.push(PokerHand::FullHouse);
        if best_hand < PokerHand::FullHouse {
            best_hand = PokerHand::FullHouse;
            best_hand_cards = full_house_cards;
        }
    }

    if let Some(flush_cards) = is_flush(cards, jokers) {
        hands_found.push(PokerHand::Flush);
        if best_hand < PokerHand::Flush {
            best_hand = PokerHand::Flush;
            best_hand_cards = flush_cards;
        }
    }

    if let Some(straight_cards) = is_straight(cards, jokers) {
        hands_found.push(PokerHand::Straight);
        if best_hand < PokerHand::Straight {
            best_hand = PokerHand::Straight;
            best_hand_cards = straight_cards;
        }
    }

    if let Some(three_of_a_kind_cards) = is_three_of_a_kind(cards) {
        hands_found.push(PokerHand::ThreeOfAKind);
        if best_hand < PokerHand::ThreeOfAKind {
            best_hand = PokerHand::ThreeOfAKind;
            best_hand_cards = three_of_a_kind_cards;
        }
    }

    if let Some(two_pair_cards) = is_two_pair(cards) {
        hands_found.push(PokerHand::TwoPair);
        if best_hand < PokerHand::TwoPair {
            best_hand = PokerHand::TwoPair;
            best_hand_cards = two_pair_cards;
        }
    }

    if let Some(pair_cards) = is_pair(cards) {
        hands_found.push(PokerHand::Pair);
        if best_hand < PokerHand::Pair {
            best_hand = PokerHand::Pair;
            best_hand_cards = pair_cards;
        }
    }

    if hands_found.is_empty() {
        if let Some(&high_card) = cards.iter().max_by_key(|card| card.rank as u8) {
            best_hand = PokerHand::HighCard;
            best_hand_cards = vec![high_card];
        }
    }

    (best_hand, hands_found, best_hand_cards)
}

pub fn preserve_order_of_hands(cards_played: &[Card], cards_used: &[Card]) -> Vec<Card> {
    cards_played.iter().filter(|c| cards_used.contains(c)).cloned().collect()
}