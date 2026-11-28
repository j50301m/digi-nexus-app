//! BT24-003 Tsunomon（ツノモン） — Digi-Egg / Yellow / Lv.2 / In-Training / [Lesser]/[Iliad]/[TS].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When your security stack is removed from, this Digimon
//!            may digivolve into a [Shaman] trait Digimon card in the hand with the digivolution
//!            cost reduced by 1.
//! Security: (none)
//! Q&A: Q5576 — answer blank on the official page (trigger after a prevented security-battle
//!      deletion); `WhenSecurityRemoved` is a §15-8-3 pending trigger resolved at the next
//!      §15-4 stable point, so the digivolve naturally happens after the prevent settles.
//!
//! References: §8-1-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_003::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt24_003::DIGIVOLVE_PICK;

/// "a [Shaman] trait Digimon card".
fn shaman_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt24_003::TRAIT_EXACT_1.matches(&d)
}

/// Inherited `[Your Turn][OPT]`: when YOUR security stack is removed from, the host may
/// digivolve into a [Shaman] Digimon hand card at −1 digivolution cost.
fn inherited_on_your_security_removed(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "when YOUR security stack is removed from"
    }
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // A "can't digivolve" restriction on the host forbids the offer (the −1 waives only memory).
    if ctx.restricted(&host, Restriction::Digivolve) {
        return Ok(Outcome::Nothing);
    }
    // Candidates: hand [Shaman] Digimon the host can digivolve into (dedupe by id —

    let mut cands: Vec<usize> = Vec::new();
    for i in ctx.blast_digivolve_candidates(&host, CardZone::Hand, &|d| shaman_digimon(d)) {
        cands.push(i);
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some(&pick) = ctx
            .pick_from_cards_prompt(
                cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect(),
                1,
                1,
                &DIGIVOLVE_PICK,
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(into) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: host,
            hand_index: into,
            payment: Payment::PrintedCost { discount: 1 },
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-003",
    name: "ツノモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When your security stack is removed from, this Digimon may digivolve into a [Shaman] trait Digimon card in the hand with the digivolution cost reduced by 1.",
            "【自分のターン】[ターンに1回]自分のセキュリティが減ったとき、このデジモンを手札の特徴に「神人型」を持つデジモンカードに支払う進化コスト-1で進化できる。",
            "【我方回合】［每回合1次］我方安全區卡片減少時，此數碼寶貝可以耗費進化消耗值-1進化成手牌中擁有「神人型」特徵的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当我方的安防卡牌减少时，可以将此数码宝贝以需支付的进化费用-1进化成手牌中拥有“神人型”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSecurityRemoved,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_on_your_security_removed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST3: CardDef = CardDef {
        number: "T-H3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Shaman] target: digivolves from a yellow Lv.3 for cost 3 (→ −1 = 2).
    static SHAMAN4: CardDef = CardDef {
        number: "T-SH4",
        name: "Shaman4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SHAMAN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A helper whose [Main] trashes YOUR OWN top security card (drives the trigger).
    static SELF_TRASHER: CardDef = CardDef {
        number: "T-STRSH",
        name: "Selftrashermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: c.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Your own security removed on your turn → the host digivolves into the [Shaman] hand card
    // for cost 3 − 1 = 2 (with the §8-1-3 bonus draw).
    #[test]
    fn digivolves_into_shaman_at_discount_on_own_security_removed() {
        let reg = Registry::new(vec![&CARD, &HOST3, &SHAMAN4, &SELF_TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-003", "T-H3"])); // carrier with Tsunomon buried
        g.players[0].battle.push(inst(2, &["T-STRSH"]));
        g.players[0].hand = vec!["T-SH4".into()];
        g.players[0].deck = vec!["T-H3".into(); 3];
        g.players[0].security = vec![SecCard::down("T-H3".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-SH4"),
            "the host digivolved into the [Shaman] hand card"
        );
        assert_eq!(c.memory, 6, "cost 3 − 1 = 2 paid");
        assert_eq!(c.players[0].hand.len(), 1, "§8-1-3 bonus draw");
    }

    // The OPPONENT's security being removed must NOT trigger this box (direction gate).
    #[test]
    fn opponent_security_removed_does_not_trigger() {
        // A helper that trashes the OPPONENT's security instead.
        static OPP_TRASHER: CardDef = CardDef {
            number: "T-OTRSH",
            name: "Opptrashermon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |c| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop {
                                player: 1 - c.controller,
                                n: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST3, &SHAMAN4, &OPP_TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-003", "T-H3"]));
        g.players[0].battle.push(inst(2, &["T-OTRSH"]));
        g.players[0].hand = vec!["T-SH4".into()];
        g.players[0].deck = vec!["T-H3".into(); 3];
        g.players[1].security = vec![SecCard::down("T-H3".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-H3"),
            "opponent-security removal never offers this box"
        );
        assert_eq!(c.memory, 8, "no cost paid");
    }
}
