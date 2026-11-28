//! BT24-024 Submarimon（サブマリモン） — Digimon / Blue+Yellow / Lv.4 / DP 5000 / play 5 / Armor Form / Free /
//!   [Aquatic]/[Iliad]/[TS].
//! Digivolve: Blue/Yellow Lv.3: Cost 3 (dual-colour line — §4-24: TWO single-colour lines).
//!   [Special Digivolution Condition] [Digivolve] [Armadillomon]/Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   ＜Armor Purge＞
//!   [When Attacking] [Once Per Turn] You may play 1 Tamer card with the [TS] trait from your
//!     hand with the play cost reduced by 2.
//! [Inherited] (none) / [Security] (none)
//!
//! - printed dual-colour requirement = blue Lv.3 cost-3 + yellow Lv.3 cost-3 lines (§4-24).
//!
//! References: §16-19, §2-3-1-2, §7-1-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_024::PLAY_GATE;
use crate::decision::prompt::catalog::bt24_024::PLAY_PICK;

/// A [TS]-trait Tamer card (the discounted play target).
fn ts_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && crate::card_query::catalog::bt24_024::TRAIT_EXACT_1.matches(&d)
}

/// `[When Attacking][OPT]`: may play 1 [TS] Tamer from hand with the play cost reduced by 2.
fn when_attacking_play_tamer(ctx: &ActivationCtx) -> RunResult {
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid) {
        return Ok(Outcome::Nothing); // "this Digimon" is the attacker
    }
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(ts_tamer))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index,
            payment: Payment::PrintedCost { discount: 2 }, // "with the play cost reduced by 2"
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-024",
    name: "サブマリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Blue/Yellow Lv.3: Cost 3 — the §4-24 dual-colour requirement = two single-colour lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Armadillomon]/Lv.3 w/[TS] trait: Cost 2 (two lines).
        DigivolveReq {
            name_exact: Some("アルマジモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::AQUATIC,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] You may play 1 Tamer card with the [TS] trait from your hand with the play cost reduced by 2.",
            "【アタック時】[ターンに1回]自分の手札から、特徴に「TS」を持つテイマーカード1枚を支払う登場コスト-2で登場できる。",
            "【攻擊時】［每回合1次］從我方手牌中，1張擁有「TS」特徵的馴獸師卡耗費登場消耗值-2即可登場。",
            "【攻击时】[每回合1次]可以从我方的手牌中，以需支付的登场费用-2登场1张拥有“TS”特征的驯兽师卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_play_tamer(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TSTAM: CardDef = CardDef {
        number: "T-TST",
        name: "Tstamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A non-[TS] Tamer — never a candidate.
    static PLAINTAM: CardDef = CardDef {
        number: "T-PTAM",
        name: "Plaintamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines_are_or_split_with_special_condition() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour requirement must be two single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("アルマジモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 2)
        );
        assert!(CARD.properties.contains(&Property::ArmorPurge));
    }

    // [When Attacking][OPT]: play the [TS] Tamer from hand for 3 − 2 = 1 memory.
    #[test]
    fn when_attacking_plays_ts_tamer_discounted() {
        let reg = Registry::new(vec![&CARD, &TSTAM, &PLAINTAM, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-024"]));
        g.players[0].hand = vec!["T-PTAM".into(), "T-TST".into()];
        g.players[1].security = vec!["T-FILL".into()]; // DP 1000 < 5000: the attacker survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Only the [TS] Tamer is offered — a single candidate at position 0.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TST")),
            "the [TS] Tamer entered the field"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PTAM"),
            "the non-[TS] Tamer stayed in hand"
        );
        assert_eq!(c.memory, 4, "cost 3 − 2 = 1 paid (5 → 4)");
    }

    // Declining the gate plays nothing.
    #[test]
    fn declining_gate_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &TSTAM, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-024"]));
        g.players[0].hand = vec!["T-TST".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "the Tamer stayed in hand");
        assert_eq!(c.memory, 5, "no cost paid");
    }
}
