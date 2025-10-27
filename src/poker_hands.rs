use std::collections::HashMap;

use ortalib::{Card, Enhancement, Joker, JokerCard, Rank, Suit, SuitColor};

pub fn group_by_ranks(cards: &[Card]) -> HashMap<Rank, Vec<&Card>> {
    let mut rank_groups = HashMap::new();

    for card in cards {
        rank_groups.entry(card.rank).or_insert(vec![]).push(card);
    }

    rank_groups
}

pub fn group_by_suits(cards: &[Card]) -> HashMap<Suit, Vec<&Card>> {
    let mut suit_groups:  HashMap<Suit, Vec<&Card>> = HashMap::new();
    let suits = vec![Suit::Spades, Suit::Hearts, Suit::Clubs, Suit::Diamonds];
    for card in cards {
        if card.enhancement == Some(Enhancement::Wild) {
            for suit in &suits {
                suit_groups.entry(*suit).or_default().push(card);
            }
        } else {
            suit_groups.entry(card.suit).or_default().push(card);
        }
    }
    suit_groups
}

pub fn group_by_suits_smeared(cards: &[Card]) -> HashMap<Suit, Vec<&Card>> {
    let mut suit_groups:  HashMap<Suit, Vec<&Card>> = HashMap::new();
    let suits = vec![Suit::Spades, Suit::Hearts, Suit::Clubs, Suit::Diamonds];
    for card in cards {
        if card.enhancement == Some(Enhancement::Wild) {
            for suit in &suits {
                suit_groups.entry(*suit).or_default().push(card);
            }
        } else if card.suit.color() == SuitColor::Red {
            suit_groups.entry(Suit::Diamonds).or_default().push(card);
            suit_groups.entry(Suit::Hearts).or_default().push(card);
        } else if card.suit.color() == SuitColor::Black {
            suit_groups.entry(Suit::Clubs).or_default().push(card);
            suit_groups.entry(Suit::Spades).or_default().push(card);
        }
    }
    suit_groups
}


pub fn is_five_of_a_kind(cards: &[Card]) -> Option<Vec<Card>> {
    let rank_groups = group_by_ranks(cards);
    for (_rank, group) in rank_groups {
        if group.len() == 5 {
            return Some(group.iter().map(|&card| *card).collect());
        }
    }
    None
}

pub fn is_flush_five(cards: &[Card], jokers: &[JokerCard]) -> Option<Vec<Card>> {
    if is_flush(cards, jokers).is_some() && is_five_of_a_kind(cards).is_some() {
        return Some(cards.to_vec());
    }
    None
}

pub fn is_flush_house(cards: &[Card], jokers: &[JokerCard]) -> Option<Vec<Card>> {
    if is_flush(cards, jokers).is_some() && is_full_house(cards).is_some() {
        return Some(cards.to_vec());
    }
    None
}

pub fn is_straight(cards: &[Card], jokers: &[JokerCard]) -> Option<Vec<Card>> {
    let (four_fingers, shortcut) = check_jokers(jokers);

    if cards.len() < 4 {
        return None;
    }

    let mut ranks: Vec<(u8, &Card)> = convert_to_ranks_low_ace(cards);
    ranks.sort();
    let straight_cards = try_to_form_straight(&ranks, shortcut, four_fingers);

    if straight_cards.len() >= 5 || (four_fingers && straight_cards.len() >= 4) {
        return Some(straight_cards);
    }

    ranks = convert_to_ranks_high_ace(cards);
    ranks.sort();
    let straight_cards = try_to_form_straight(&ranks, shortcut, four_fingers);

    if straight_cards.len() >= 5 || (four_fingers && straight_cards.len() >= 4) {
        return Some(straight_cards);
    }

    None
}

fn check_jokers(jokers: &[JokerCard]) -> (bool, bool) {
    let mut four_fingers = false;
    let mut shortcut = false;
    
    for joker in jokers {
        match joker.joker {
            Joker::FourFingers => four_fingers = true,
            Joker::Shortcut => shortcut = true,
            _ => {},
        }
    }
    
    (four_fingers, shortcut)
}

fn convert_to_ranks_low_ace(cards: &[Card]) -> Vec<(u8, &Card)> {
    cards.iter().map(|card| {
        (match card.rank {
            Rank::Jack => 11,
            Rank::Queen => 12,
            Rank::King => 13,
            Rank::Ace => 14,
            _ => card.rank.rank_value() as u8,
        }, card)
    }).collect()
}

fn convert_to_ranks_high_ace(cards: &[Card]) -> Vec<(u8, &Card)> {
    cards.iter().map(|card| {
        (match card.rank {
            Rank::Jack => 11,
            Rank::Queen => 12,
            Rank::King => 13,
            Rank::Ace => 1,
            _ => card.rank.rank_value() as u8,
        }, card)
    }).collect()
}

fn try_to_form_straight(ranks: &[(u8, &Card)], shortcut: bool, four_fingers: bool) -> Vec<Card> {
    let mut straight_cards = Vec::new();

    for i in 1..ranks.len() {
        if !(ranks[i - 1].0 + 1 == ranks[i].0 || shortcut && ranks[i - 1].0 + 2 == ranks[i].0) {
            if four_fingers {
                if straight_cards.len() != 4 {
                    straight_cards.clear();
                } else {
                    break;
                }
            } else {
                break;
            }
        } else {
            let card1 = *ranks[i - 1].1;
            let card2 = *ranks[i].1;

            if !straight_cards.contains(&card1) {
                straight_cards.push(card1);
            }
            if !straight_cards.contains(&card2) {
                straight_cards.push(card2);
            }
        }
    }

    straight_cards
}

pub fn is_flush(cards: &[Card], jokers: &[JokerCard]) -> Option<Vec<Card>> {
    let mut required_count = 5;
    let mut suit_groups = group_by_suits(cards);
    for joker in jokers {
        if joker.joker == Joker::FourFingers {
            required_count = 4;
        } else if joker.joker == Joker::SmearedJoker {
            suit_groups = group_by_suits_smeared(cards);
        }
    }
    

    for (_suit, group) in suit_groups {
        if group.len() >= required_count {
            return Some(group.iter().map(|&card| *card).collect());
        }
    }
    None
}


pub fn check_if_same_cards(cards1: &[Card], cards2: &[Card]) -> bool {
    if cards1.len() != cards2.len() {
        return false;
    }

    let mut sorted1 = cards1.to_vec();
    let mut sorted2 = cards2.to_vec();

    sorted1.sort();
    sorted2.sort();

    sorted1 == sorted2
}

pub fn is_straight_flush(cards: &[Card], jokers: &[JokerCard]) -> Option<Vec<Card>> {
    let is_straight = is_straight(cards, jokers);
    let is_flush = is_flush(cards, jokers);
    
    if let (Some(straight), Some(flush)) = (is_straight.as_ref(), is_flush.as_ref()) {
        if !check_if_same_cards(straight, flush) {
            return Some(cards.to_vec());
        }
        return is_flush;
    }
    None
}

pub fn is_four_of_a_kind(cards: &[Card]) -> Option<Vec<Card>> {
    let rank_groups = group_by_ranks(cards);
    for (_rank, group) in rank_groups {
        if group.len() >= 4 {
            return Some(group.iter().map(|&card| *card).collect());
        }
    }
    None
}

pub fn is_full_house(cards: &[Card]) -> Option<Vec<Card>> {
    let rank_groups = group_by_ranks(cards);
    let mut three_of_a_kind = None;
    let mut pair = None;
    
    for (_rank, group) in rank_groups {
        match group.len() {
            3 => three_of_a_kind = Some(group),
            2 => pair = Some(group),
            _ => {}
        }
    }
    
    if let (Some(three), Some(two)) = (three_of_a_kind, pair) {
        let mut full_house = Vec::new();
        full_house.extend(three.iter().cloned());
        full_house.extend(two.iter().cloned());
        return Some(full_house);
    }
    None
}

pub fn is_three_of_a_kind(cards: &[Card]) -> Option<Vec<Card>> {
    let rank_groups = group_by_ranks(cards);
    for (_rank, group) in rank_groups {
        if group.len() >= 3 {
            return Some(group.iter().map(|&card| *card).collect());
        }
    }
    None
}

pub fn is_two_pair(cards: &[Card]) -> Option<Vec<Card>> {
    let rank_groups = group_by_ranks(cards);
    let mut pairs = Vec::new();
    
    for (_rank, group) in rank_groups {
        if group.len() == 2 {
            pairs.push(group);
        } else if group.len() >= 4 {
            pairs.push(group);
            // just to say it contains two pair
            return Some(Vec::new());
        }
    }
    
    if pairs.len() == 2 {
        let mut two_pair = Vec::new();
        two_pair.extend(pairs[0].iter().cloned());
        two_pair.extend(pairs[1].iter().cloned());
        return Some(two_pair);
    }

    None
}

pub fn is_pair(cards: &[Card]) -> Option<Vec<Card>> {
    let rank_groups = group_by_ranks(cards);
    for (_rank, group) in rank_groups {
        if group.len() >= 2 {
            return Some(group.iter().map(|&card| *card).collect());
        }
    }
    None
}
