//! BT11-016 Phoenixmon（ホウオウモン） — Red Digimon, Lv.6, DP 11000, play cost 11, Mega, [Holy Beast], Vaccine.
//! Digivolve: Red Lv.5: Cost 3.
//! Effect: [Your Turn][Once Per Turn] When a card is removed from your opponent's security stack, you
//!           may activate 1 of this Digimon's [On Deletion] effects.
//!         [On Deletion] You may play 1 red Digimon card with [Avian], [Bird], [Beast], [Animal], or
//!           [Sovereign], other than [Sea Animal], in one of its traits and 3000 DP or less from your
//!           hand without paying the cost. For each red Tamer you have in play, add 2000 to the maximum
//!           DP of the card you can play by this effect.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q2058, Q2059, Q2060, Q2061.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_016::ACTIVATE_GATE;
use crate::decision::prompt::catalog::bt11_016::PLAY_GATE;
use crate::decision::prompt::catalog::bt11_016::PLAY_PICK;

/// Q2059: 「特徴に「鳥」か「獣」を含む」 — a substring of the Japanese trait, so 巨鳥型 and 聖獣型
/// count while 水棲哺乳類型 (the English face's [Sea Animal]) does not.
fn eligible_trait_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt11_016::TRAIT_CONTAINS_1.matches(&d)
        || crate::card_query::catalog::bt11_016::TRAIT_CONTAINS_2.matches(&d)
}

/// Count of red Tamers the controller has in play — the Q2060 DP-cap scaling.
fn red_tamer_count(ctx: &Ctx) -> i32 {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_tamer() && d.has_color(Color::Red))
        })
        .count() as i32
}

/// effect[0]: when the opponent's security is reduced on the controller's own turn, may activate
/// THIS Digimon's own `[On Deletion]` box (self-target — it is not actually deleted).
fn on_opp_security_removed(ctx: &ActivationCtx) -> RunResult {
    // [Your Turn]: only on the controller's own turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&ACTIVATE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
        invocation: EffectInvocation {
            as_this_effect: None,

            all_boxes: false,
            under_card: None,
            optional: false,
        },
        target_iid: me,
        when: When::OnDeletion,
        include_under: false,
        only_bottom: false,
        only_top_under: false,
    }]))
}

/// effect[1] `[On Deletion]`: optionally play 1 eligible red Digimon (DP ≤ cap) from hand free. The
/// cap = 3000 + 2000 × red-Tamer-count (Q2060), snapshot at resolution.
fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cap = 3000 + 2000 * red_tamer_count(ctx);
    // Hand candidates: a RED Digimon with the eligible trait whose printed DP ≤ cap.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_colors().contains(&Color::Red)
                    && d.is_dp_at_most(cap)
                    && eligible_trait_card(d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // A single optional "you may play 1 …": a labeled yes/no gate (skip the whole clause when no
    // candidate), then a mandatory labeled pick.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let pick = ctx.for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
        )?;
        let Some(&choice) = pick.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(hand_idx, _)) = cands.get(choice) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: hand_idx,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-016",
    name: "ホウオウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 red Digimon card with [Avian], [Bird], [Beast], [Animal], or [Sovereign], other than [Sea Animal], in one of its traits and 3000 DP or less from your hand without paying the cost. For each red Tamer you have in play, add 2000 to the maximum DP of the card you can play by this effect.",
                "【消滅時】自分の手札から、特徴に「鳥」か「獣」を含むDP3000以下の赤のデジモンカード1枚をコストを支払わずに登場できる。赤の自分のテイマー1体ごとに、登場させるカードのDP上限+2000。",
                "【消滅時】從我方手牌中，1張含有「鳥」或「獸」特徵DP值3000以下的紅色數碼寶貝卡不需耗費消耗值即可登場。我方每有1隻紅色馴獸師，可登場的卡片DP值上限+2000。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张特征中包含“鸟”或“兽”且DP不高于3000的红色数码宝贝卡牌。我方的场上每存在1张红色驯兽师，登场卡牌的DP上限+2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When a card is removed from your opponent's security stack, you may activate 1 of this Digimon's [On Deletion] effects.",
                "【自分のターン】[ターンに1回]相手のセキュリティが減ったとき、このデジモンの【消滅時】効果1つを発揮できる。",
                "【我方回合】［每回合1次］對方安全區卡片減少時，可以發揮此數碼寶貝1項【消滅時】的效果。",
                "【我方的回合】[每回合1次]当对方的安防卡牌减少时，可以发动此数码宝贝的1个【消灭时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn] — Q2058 single activation per turn
                condition: None,
                run: |ctx| on_opp_security_removed(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A red [Beast] Digimon, DP 3000 (within the base cap).
    static BEAST3K: CardDef = CardDef {
        number: "T-B3K",
        name: "Beastmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // A red [Beast] Digimon DP 5000 — only playable with ≥1 red Tamer (cap 5000).
    static BEAST5K: CardDef = CardDef {
        number: "T-B5K",
        name: "Bigbeastmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // A [Sea Animal] red Digimon DP 1000 — excluded by trait (Q2059).
    static SEAANIMAL: CardDef = CardDef {
        number: "T-SEA",
        name: "Seamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC_OPT: CardDef = CardDef {
        number: "T-SOPT",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn][OPT] on the opponent's security being removed (during this Digimon's attack), the
    // self [On Deletion] is invoked → play a 3000-DP [Beast] free.
    #[test]
    fn opp_security_removed_invokes_on_deletion_plays_beast() {
        let reg = Registry::new(vec![&CARD, &BEAST3K, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        let mut atk = inst(1, &["BT11-016"]);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-B3K".into()];
        g.players[1].security = vec!["T-SOPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B3K")),
            "the [Beast] Digimon was played free via the invoked [On Deletion]"
        );
    }

    // The DP cap scales: with 1 red Tamer in play, a 5000-DP [Beast] becomes playable (cap 5000).
    #[test]
    fn red_tamer_raises_dp_cap() {
        let reg = Registry::new(vec![&CARD, &BEAST5K, &RED_TAMER, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        let mut atk = inst(1, &["BT11-016"]);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[0].battle.push(inst(2, &["T-RTMR"])); // 1 red Tamer → cap 5000
        g.players[0].hand = vec!["T-B5K".into()];
        g.players[1].security = vec!["T-SOPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B5K")),
            "the 5000-DP [Beast] became playable with a red Tamer raising the cap"
        );
    }

    // Regression: "each red Tamer you have in play" counts CURRENT colour. A
    // printed-blue Tamer an effect made red (§2-2 gained colour, Q1728) raises the cap to 5000,
    // so the 5000-DP [Beast] is playable. (The printed read counted 0 and kept the cap at 3000.)
    #[test]
    fn a_tamer_that_is_red_only_by_effect_raises_dp_cap() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BTMR",
            name: "Bluetamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BEAST5K, &BLUE_TAMER, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        let mut atk = inst(1, &["BT11-016"]);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        let mut tamer = inst(2, &["T-BTMR"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["T-B5K".into()];
        g.players[1].security = vec!["T-SOPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B5K")),
            "the Tamer is red NOW ⇒ cap 5000 ⇒ the 5000-DP [Beast] was played"
        );
    }

    // Trait gate: a [Sea Animal] card is excluded (Q2059) — never a candidate.
    #[test]
    fn sea_animal_excluded() {
        assert!(
            !eligible_trait_card(LiveCard::loose(&SEAANIMAL)),
            "[Sea Animal] is excluded"
        );
        assert!(
            eligible_trait_card(LiveCard::loose(&BEAST3K)),
            "[Beast] is eligible"
        );
    }
}
