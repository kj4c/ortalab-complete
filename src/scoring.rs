use log::debug;
use ortalib::{Card, Chips, Edition, Enhancement, Joker, JokerCard, Mult, PokerHand, Round};
use crate::{find_hand::{find_all_hands_with_cards, preserve_order_of_hands}, joker::{independent_jokers, on_held_jokers, on_scored_jokers}};

pub fn hand_score(jokers: &[JokerCard], held_cards: &[Card], mut total_chips: f64, mut total_mult: f64, retriggers: i64) -> (Chips, Mult) {
    for card in held_cards {
        debug!("Processing card: {:?} {:?}", card.rank, card.suit);
        debug!("============================================");
        for _ in 0..retriggers {
            // first give enhancement of Steel
            if card.enhancement == Some(Enhancement::Steel) {
                total_mult *= 1.5;
                debug!("Steel enhancement applied. New multiplier: {}", total_mult);
            }

            // give on held perks
            (total_chips, total_mult) = on_held_jokers(jokers, held_cards, card, total_chips, total_mult);

            debug!("Curr Chips: {:?} Curr Mult: {:?}", total_chips, total_mult);
            debug!("Retrigger activated for {:?}", card);
        }
    }
    
    debug!("Final hand score: Chips = {}, Multiplier = {}", total_chips, total_mult);
    (total_chips, total_mult)
}

fn enhancement_calc(enhancement: &Enhancement, mut chips: f64, mut mult: f64) -> (Chips, Mult) {
    match enhancement {
        Enhancement::Mult => {
            mult += 4.0;
            debug!("Mult enhancement applied. New multiplier: {}", mult);
        },
        Enhancement::Bonus => {
            chips += 30.0;
            debug!("Bonus enhancement applied. New chips: {}", chips);
        },
        Enhancement::Glass => {
            mult *= 2.0;
            debug!("Glass enhancement applied. New multiplier: {}", mult);
        },
        _ => {}
    }

    (chips, mult)
}
pub fn edition_calc_no_poly(edition: &Edition, mut chips: f64, mut mult: f64) -> (Chips, Mult) { 
    match edition {
        Edition::Foil => {
            chips += 50.0;
            debug!("Foil edition applied. New chips: {}", chips);
        },
        Edition::Holographic => {
            mult += 10.0;
            debug!("Holographic edition applied. New multiplier: {}", mult);
        }
        _ => {}
    }
    (chips, mult)
}

pub fn edition_calc(edition: &Edition, mut chips: f64, mut mult: f64) -> (Chips, Mult) { 
    match edition {
        Edition::Foil => {
            chips += 50.0;
            debug!("Foil edition applied. New chips: {}", chips);
        },
        Edition::Holographic => {
            mult += 10.0;
            debug!("Holographic edition applied. New multiplier: {}", mult);
        }
        Edition::Polychrome => {
            mult *= 1.5;
            debug!("Polychrome edition applied. New multiplier: {}", mult);
        }
    }
    (chips, mult)
}

pub fn played_score(jokers: &[JokerCard], poker_hand: &PokerHand, cards: &Vec<Card>, retriggers: i64) -> (Chips, Mult) {
    let (mut chips, mut mult) = poker_hand.hand_value();
    debug!("Base hand value for {:?}: Chips = {}, Multiplier = {}", poker_hand, chips, mult);

    for card in cards {
        debug!("=======================================");
        debug!("Processing played card: {:?} {:?} {:?} {:?}", card.rank, card.suit, card.enhancement, card.edition);
        debug!("=======================================");

        let mut i = 0;
        while i < retriggers {
            chips += card.rank.rank_value();
            debug!("Rank value added: {}. New chips: {}", card.rank.rank_value(), chips);
    
            if let Some(enhancement) = &card.enhancement {
                (chips, mult) = enhancement_calc(enhancement, chips, mult);
            }
    
            if let Some(edition) = &card.edition {
                (chips, mult) = edition_calc(edition, chips, mult);
            }
    
            // on scored jokers activate for this card
            (chips, mult) = on_scored_jokers(jokers, card, cards, chips,mult);
            
            // not face end it
            if ! card.rank.is_face() && ! jokers.iter().any(|jc| jc.joker == Joker::Pareidolia) {
                debug!("NOT FACE ");
                break;
            }

            // reloop
            debug!("RETRIGGER!!! {:?}", retriggers);
            i += 1;
        }
    }

    debug!("Final played score: Chips = {}, Multiplier = {}", chips, mult);
    (chips, mult)
}

// takes in the entire round
pub fn final_score(mut round: Round) -> (Chips, Mult) {
    debug!("Calculating final score for the round...");
    // first clone all jokers!

    if !round.jokers.is_empty() {
        for joker_i in (0..round.jokers.len() - 1).rev() {
            if round.jokers[joker_i].joker == Joker::Blueprint {
                let next_index = joker_i + 1;
                let next_joker = &round.jokers[next_index];
        
                round.jokers[joker_i].joker = next_joker.joker;
            }
        }
    }
   
    // println!("{:?}", round.jokers);
    // find best hand
    let (hand, hands, cards_used_unordered) = find_all_hands_with_cards(&round.cards_played, &round.jokers);
    debug!("Best hand determined: {:?}", hand);

    // preserve order of best hand
    let mut cards_used = preserve_order_of_hands(&round.cards_played, &cards_used_unordered);

    let mut scored_retrigger = 1;
    let mut hand_retrigger = 1;
    for joker in &round.jokers {
        if joker.joker == Joker::SockAndBuskin {
            scored_retrigger += 1;
        }
        if joker.joker == Joker::Mime {
            hand_retrigger += 1;
        }
    }

    // if splash joker is present make cards_used = all cards
    if round.jokers.iter().any(|jc| jc.joker == Joker::Splash) {
        cards_used = round.cards_played.clone();
    }

    // count the score of the cards played
    let (mut total_chips, mut total_mult) = played_score(&round.jokers, &hand, &cards_used, scored_retrigger);

    // in hand cards
    (total_chips, total_mult) = hand_score(&round.jokers,&round.cards_held_in_hand, total_chips, total_mult, hand_retrigger);
    debug!("Held cards score: Chips = {}, Final Multiplier = {}", total_chips, total_mult);

    // independent joker score & joker editions
    (total_chips, total_mult) = independent_jokers(&round.jokers, &hands, &cards_used, &round.cards_held_in_hand, total_chips, total_mult);
    debug!("Joker score: Chips = {}, Joker Multiplier = {}", total_chips, total_mult);
        
    debug!("Final total score: Chips = {}, Multiplier = {}", total_chips, total_mult);
    (total_chips, total_mult)
}
