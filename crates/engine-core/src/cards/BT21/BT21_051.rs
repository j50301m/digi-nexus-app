//! BT21-051 Puppetmon ACE（ピノッキモンACE） — Digimon / Green·Black / Lv.6 / DP 12000 / play 7 / Mega / Virus /
//!   [Puppet]·[WG]. (Rule) Trait: Has [Vegetation] Type.
//! Digivolve: Green·Black Lv.5: Cost 4.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[WG] trait: Cost 3
//!   {Hand} [Counter] ＜Blast Digivolve＞
//!   ＜Reboot＞ ＜Blocker＞
//!   [On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, return 1 of
//!     their suspended Digimon to the bottom of the deck.
//! [Special Rule] ＜Overflow (-4)＞
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)
//!
//! - digivolve: printed Green·Black Lv.5 cost-4 = TWO single-colour OR lines (§4-24 DC OR-split) PLUS
//!   the special `[Digivolve] Lv.5 w/[WG] trait: Cost 3` line.
//!
//! - properties: ＜Blast Digivolve＞ + ＜Reboot＞ + ＜Blocker＞ + ＜Overflow (-4)＞.
//!
//! - effect[0] `{Hand}[Counter]` ＜Blast Digivolve＞ (the BT18-071 ACE template): blast-digivolve a legal
//!   source into THIS card for cost 0.
//!
//! References: §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_051::DEDIGIV_PICK;
use crate::decision::prompt::catalog::bt21_051::RETURN_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT21-051");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

fn return_suspended_opponent(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid,
        top: false,
    }]))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PICK)?
    else {
        return return_suspended_opponent(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve { iid, max: 2 }],
        |ctx, _| return_suspended_opponent(ctx),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-051",
    name: "ピノッキモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed Green·Black Lv.5 cost-4 = TWO single-colour OR lines (§4-24 DC OR-split).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[WG] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            traits: &["WG"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::WG],
    rule_traits: &["植物型"],
    also_named: &["ピノッキモン"],
    properties: &[
        Property::BlastDigivolve,
        Property::Reboot,
        Property::Blocker,
        Property::Overflow(4),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, return 1 of their suspended Digimon to the bottom of the deck.",
                "【登場時】【進化時】相手のデジモン1体を≪退化2≫。その後、レスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化2》。之後，將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化2》。此后，将对方1只休息状态的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "WGmon5",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::WG],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_MID: CardDef = CardDef {
        number: "T-OM",
        name: "OppMid",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn icons_alias_and_rule_trait() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Reboot));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(crate::test_name_is(&CARD, "ピノッキモン"));
        assert!(crate::test_name_is(&CARD, "ピノッキモンACE"));
        assert!(crate::test_base_traits(&CARD).any(|t| t == "植物型"));
        // Dual-colour digivolve is OR (§4-24), not AND.
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.colors.len() <= 1)
        );
    }

    // effect[0] {Hand}[Counter] ＜Blast Digivolve＞: blast-digivolve a legal source into this ACE free
    // during an opponent's attack counter window.
    #[test]
    fn blast_counter_from_hand_during_attack() {
        static ATK51: CardDef = CardDef {
            number: "T-ATK51",
            name: "Atk51mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV5, &ATK51]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ATK51"], false));
        g.players[1].battle.push(inst(2, &["T-L5"], true)); // the suspended attack target / blast source
        g.players[1].hand = vec!["BT21-051".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision
        );
        // §11-3-1: the counter window IS the declaration — take the only offer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.intent,
                        PickIntent::DigivolveCost
                    );
                    assert_eq!(labels.len(), 2);
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { options, min, .. } if min > 0 => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let inst2 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert_eq!(
            inst2.stack(),
            vec!["T-L5", "BT21-051"],
            "blast-digivolved into Puppetmon ACE"
        );
    }

    // [On Play]: ＜De-Digivolve 2＞ an opponent, then return a suspended opponent to the deck bottom
    // (separate effect slot from [When Digivolving]'s identical body).
    #[test]
    fn on_play_dedigivolves_and_returns_suspended() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &OPP_MID, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-051".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-OB", "T-OM", "T-OT"], false));
        let deck_before = g.players[1].deck.len();
        g.players[1].battle.push(inst(11, &["T-OB"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "opponent A was ＜De-Digivolve 2＞'d to its Lv.3 base on play"
        );
        assert_eq!(
            c.players[1].deck.len(),
            deck_before + 1,
            "B returned to the deck bottom"
        );
    }

    // [When Digivolving]: ＜De-Digivolve 2＞ an opponent, then return a suspended opponent to the deck bottom.
    #[test]
    fn digivolving_dedigivolves_and_returns_suspended() {
        let reg = Registry::new(vec![&CARD, &LV5, &OPP_BASE, &OPP_MID, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"], false)); // Lv.5 [WG] source (special line cost 3)
        g.players[0].hand = vec!["BT21-051".into()];
        g.players[0].deck = vec!["T-OB".into()]; // §8-1-3 draw fodder
        // opponent A: a Lv.5 over Lv.4 over Lv.3 base → De-Digivolve 2 peels 2 tops.
        g.players[1]
            .battle
            .push(inst(10, &["T-OB", "T-OM", "T-OT"], false));
        // opponent B: SUSPENDED → the return target.
        let deck_before = g.players[1].deck.len();
        g.players[1].battle.push(inst(11, &["T-OB"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The Lv.5 green [WG] source matches BOTH the green-Lv.5-cost-4 line AND the
                // Lv.5-WG-cost-3 line → engine raises ChooseMode for the digivolve-cost line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // De-Digivolve target
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11])) // suspended return target
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "opponent A was ＜De-Digivolve 2＞'d to its Lv.3 base"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the suspended opponent B left the field"
        );
        assert_eq!(
            c.players[1].deck.len(),
            deck_before + 1,
            "B returned to the deck bottom"
        );
    }
}
