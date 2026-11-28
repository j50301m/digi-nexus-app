//! BT8-065 CatchMamemon（キャッチマメモン） — Black Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Mutant], Data.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: [When Digivolving] You may return up to 4 Digimon cards with [Mamemon] in their names from
//!         your hand and/or trash to the top of your deck in any order. If you return 3 or more cards
//!         with this effect, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the
//!         top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a
//!         level 3 Digimon, you can't trash any more cards.)
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]`: an "up to 4" mass return over the COMBINED hand ∪ trash pool of
//!   [Mamemon]-name Digimon cards (Q1747: any mix across both zones, total ≤ 4). "Up to N / any
//!   number" ⇒ a LABELED multi-pick (NOT gated, per the decision-UX rule). Each pick maps back to its
//!   `(zone, index)`; hand picks become `Op::ReturnHandToDeckTop` (emitted HIGH→LOW index so earlier
//!   removals don't shift later ones), trash picks one `Op::ReturnTrashToDeck { indices }` (the op
//!   itself removes high→low). "[Mamemon] in its name" is alias-aware (`name_contains`), so BT8-061
//!   Thundermon / BT8-068 BanchoMamemon count.
//! - the ＜De-Digivolve 1＞ rider fires ONLY if 3+ cards were returned (`returned >= 3`): a mandatory
//!   labeled pick of 1 opponent Digimon → `Op::DeDigivolve { max: 1 }` (no-op when the opponent has
//!   no Digimon — the count gate already requires the return, the target pick simply skips if empty).

use crate::card_query::catalog::bt8_065 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_065::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt8_065::RETURN_PICK;

/// A Digimon card with [Mamemon] in its name (alias-aware).
fn mamemon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_MAMEMON.matches(&d)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Combined candidate pool: (zone, zone-index, card) over hand-Mamemon then trash-Mamemon.
    let mut options: Vec<(Zone, usize, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(mamemon_digimon) {
            options.push((Zone::Hand, i, c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(mamemon_digimon) {
            options.push((Zone::Trash, i, c.clone()));
        }
    }
    let mut ops: Vec<Op> = Vec::new();
    if !options.is_empty() {
        let cap = options.len().min(4) as u8;
        let opts: Vec<CardId> = options.iter().map(|(_, _, c)| c.clone()).collect();
        let zones: Vec<CardZone> = options
            .iter()
            .map(|(z, _, _)| match z {
                Zone::Hand => CardZone::Hand,
                _ => CardZone::Trash,
            })
            .collect();
        // "up to 4" — labeled mass pick, min 0 (you MAY return; an empty pick is legal).
        let picks = ctx.for_ordered_placement(
            ctx.pick_from_cards_zoned_prompt(opts, zones, 0, cap, &RETURN_PICK),
            &[],
        )?;
        let cards = picks
            .into_iter()
            .filter_map(|j| options.get(j))
            .map(|(zone, index, _)| match zone {
                Zone::Hand => DeckReturnSource::RevealedHand(*index),
                _ => DeckReturnSource::Trash(*index),
            })
            .collect();
        ops.extend(
            Simultaneous::ReturnCardsToDeckTop {
                order: PlacementOrder::Selected,
                player: p,
                cards,
            }
            .into_ops(),
        );
    }
    if ops.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let count = ops.len();
    Ok(Outcome::then_sequence(ops, move |ctx, applied| {
        let returned: usize = (0..count).map(|i| applied.count(i)).sum();
        if returned < 3 {
            return Ok(Outcome::Nothing);
        }
        Ok(
            match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)? {
                Some(iid) => Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]),
                None => Outcome::Nothing,
            },
        )
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-065",
    name: "キャッチマメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may return up to 4 Digimon cards with [Mamemon] in their names from your hand and/or trash to the top of your deck in any order. If you return 3 or more cards with this effect, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
            "【進化時】自分の手札かトラッシュから、名称に「マメモン」を含むデジモンカード4枚までを好きな順番でデッキの上に戻せる。この効果で3枚以上戻したとき、相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
            "【進化時】從我方的手牌或廢卡區中，可將至多4張名稱包含「豆豆獸」的數碼寶貝卡依任意順序放回卡組上面。以此效果放回3張卡片以上時，將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
            "【进化时】可以从我方的手牌或废弃区中，将最多4张名称中包含“豆豆兽”的数码宝贝卡牌自选顺序放回到卡组最上方。当通过此效果被放回的卡牌为3张或更多时，将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Mamemon]-name Digimon card (hand/trash candidate).
    static MAMEMON: CardDef = CardDef {
        number: "T-MAME",
        name: "マメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A non-Mamemon card — never a candidate.
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Digimon stack with a digivolution card, for the ＜De-Digivolve 1＞.
    static OPP_TOP: CardDef = CardDef {
        number: "T-OPPT",
        name: "Opptop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OPPU",
        name: "Oppunder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g
    }

    // Return 3 cards (2 from hand + 1 from trash) → ≥3 ⇒ ＜De-Digivolve 1＞ the opponent's Digimon
    // (its top digivolution card is trashed).
    #[test]
    fn return_three_then_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &BASE, &MAMEMON, &OPP_TOP, &OPP_UNDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"])); // digivolve source
        g.players[0].hand = vec!["BT8-065".into(), "T-MAME".into(), "T-MAME".into()];
        g.players[0].trash = vec!["T-MAME".into()];
        g.players[0].deck = vec!["T-BASE".into(); 3]; // §8-1-3 draw filler
        // Opponent Digimon: top OPP_TOP over OPP_UNDER (a De-Digivolve target).
        g.players[1].battle.push(inst(10, &["T-OPPU", "T-OPPT"]));
        let mut e = Engine::new(g, &reg);
        // After playing CatchMamemon (idx 0) from hand the hand candidates are the 2 T-MAME (now at
        // hand indices 0,1 since CatchMamemon left), plus 1 trash T-MAME → pool of 3.
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 3, "2 hand + 1 trash [Mamemon] candidates");
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2]),
                    ) // return all 3
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(!e.game().players[0].hand.iter().any(|c| c == MAMEMON.number));
                    assert!(
                        !e.game().players[0]
                            .trash
                            .iter()
                            .any(|c| c == MAMEMON.number)
                    );
                    assert_eq!(
                        e.game().players[0]
                            .deck
                            .iter()
                            .filter(|c| c.as_str() == MAMEMON.number)
                            .count(),
                        3
                    );
                    assert!(
                        options.contains(&10),
                        "the opponent Digimon is the De-Digivolve target"
                    );
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(e.events().iter().any(|event| matches!(event, ClientEvent::Revealed { cards, .. } if cards == &["T-MAME", "T-MAME", "T-MAME"])), "the complete public placement order includes the two hand cards");
        let c = e.committed();
        // 3 Mamemon went to the deck top; hand + trash now hold no T-MAME.
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-MAME"),
            "hand Mamemon returned"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-MAME"),
            "trash Mamemon returned"
        );
        // ＜De-Digivolve 1＞: the opponent's top digivolution card (OPP_TOP) was trashed → now OPP_UNDER on top.
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on field");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OPPU"),
            "top card de-digivolved"
        );
    }

    // Return only 2 cards → fewer than 3 ⇒ NO ＜De-Digivolve＞ (the opponent's stack is untouched).
    #[test]
    fn return_two_no_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &BASE, &MAMEMON, &OPP_TOP, &OPP_UNDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT8-065".into(), "T-MAME".into(), "T-MAME".into()];
        g.players[0].deck = vec!["T-BASE".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPPU", "T-OPPT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                } // return 2
                DecisionKind::ChooseDigimon { .. } => panic!("no De-Digivolve when <3 returned"),
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on field");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OPPT"),
            "opponent stack untouched (<3)"
        );
    }

    // "You may" / no candidate: with no [Mamemon] in hand or trash, the whole effect adds nothing.
    #[test]
    fn no_mamemon_returns_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &OTHER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT8-065".into(), "T-OTH".into()];
        g.players[0].deck = vec!["T-BASE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "no [Mamemon] candidates ⇒ no return prompt"
        );
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-OTH"),
            "non-Mamemon untouched"
        );
    }
}
