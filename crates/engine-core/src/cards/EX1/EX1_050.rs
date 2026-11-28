//! EX1-050 MetalMamemon（メタルマメモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Data / [Cyborg].
//! Digivolve: Black Lv.4: Cost 3.
//! [Effect] [When Digivolving] You may reveal the top 3 cards of your deck. Add 1 level 6 Digimon card
//!   with [Machine] in its traits among them to your hand. Trash the remaining cards.
//! [Inherited] [When Attacking] If this Digimon has [Machine] in its traits, delete 1 of your
//!   opponent's Digimon with a play cost of 5 or less.
//! [Security] (none)
//! Q&A:
//!   Q3235 — the `[When Digivolving]` "You may" reveal is optional (you can decline entirely); BUT
//!   once you reveal, you must perform the rest (add + trash) to the best of your ability.

use crate::card_query::catalog::ex1_050 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_050::DELETE_PICK;
use crate::decision::prompt::catalog::ex1_050::REVEAL_GATE;

/// A level-6 Digimon card with the [Machine] trait (the "add 1 … among them" predicate).
fn level6_machine_digimon(c: &impl CardTraits) -> bool {
    c.is_digimon_card() && c.is_level(6) && c.matches_trait(&query::PRINTED_1)
}

/// `[When Digivolving]` body: the optional reveal gate (Q3235), then the mandatory add-1 / trash-rest.
fn reveal_add_level6_machine(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&REVEAL_GATE)? {
        return Ok(Outcome::Nothing);
    }
    reveal_add_one_trash_rest(ctx, 3, level6_machine_digimon)
}

/// Inherited `[When Attacking]`: if the CARRIER's top has the [Machine] trait, delete 1 opponent
/// Digimon with a play cost of 5 or less (a mandatory single delete; no-op if no such target).
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has [Machine] in its traits" — read the carrier's effective top traits.
    let has_machine = top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| crate::card_query::catalog::ex1_050::PRINTED_1.matches(&d));
    if !has_machine {
        return Ok(Outcome::Nothing);
    }
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(5),
        false,
        &DELETE_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX1-050",
    name: "メタルマメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If this Digimon has [Machine] in its traits, delete 1 of your opponent's Digimon with a play cost of 5 or less.",
                "【アタック時】このデジモンが特徴に「マシーン型」を持つとき、登場コスト5以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】此數碼寶貝擁有「機械型」的特徵時，消滅對方1隻登場消耗值5以下的數碼寶貝。",
                "【攻击时】当此数码宝贝拥有“机械型”特征时，消灭对方1只登场费用不高于5的数码宝贝。",
            ),
        },
        EffectText {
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
                "[When Digivolving] You may reveal the top 3 cards of your deck. Add 1 level 6 Digimon card with [Machine] in its traits among them to your hand. Trash the remaining cards.",
                "【進化時】自分のデッキの上から3枚オープンできる。その中の特徴に「マシーン型」を持つLv.6のデジモンカード1枚を手札に加える。残ったカードは破棄する。",
                "【進化時】可以從我方卡組最上面翻開3張卡片。將其中1張擁有「機械型」特徵的Lv.6數碼寶貝卡加入手牌。廢除其餘卡片。",
                "【进化时】可以翻开我方卡组最上方的3张卡牌。将其中1张拥有“机械型”特征的Lv.6数码宝贝卡牌加入手牌，剩余的卡牌丢弃。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_level6_machine(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static L6MACHINE: CardDef = CardDef {
        number: "T-L6M",
        name: "Bigマッハモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // A [Machine] Digimon top the inherited box rides under (a high-DP attacker).
    static MACHINE_TOP: CardDef = CardDef {
        number: "T-MCH",
        name: "マッハモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // A NON-[Machine] top (the inherited condition fails under it).
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // Opponent Digimon: one cheap (≤5, the delete target) and one expensive (>5, the attack target).
    static CHEAP: CardDef = CardDef {
        number: "T-CHP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: reveal top 3 → add the Lv.6 [Machine] Digimon → trash the rest.
    #[test]
    fn when_digivolving_adds_level6_machine() {
        let reg = Registry::new(vec![&CARD, &SRC, &L6MACHINE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX1-050".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-L6M".into(),
            "T-FILL".into(),
            "T-FILL".into(), // drawn by §8-1-3
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-L6M"),
            "the Lv.6 [Machine] Digimon was added"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the rest was trashed"
        );
    }

    // Inherited [When Attacking]: carrier top is [Machine] → attacking deletes the ≤5-cost opponent
    // Digimon (the only eligible target — forced), leaving the >5-cost one.
    #[test]
    fn inherited_deletes_cheap_opponent_while_machine() {
        let reg = Registry::new(vec![&CARD, &MACHINE_TOP, &CHEAP, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-050", "T-MCH"])); // [Machine] top, EX1-050 buried
        let mut big = inst(10, &["T-BIG"]);
        big.suspended = true; // a legal (suspended) attack target
        g.players[1].battle.push(big);
        let mut cheap = inst(11, &["T-CHP"]);
        cheap.suspended = true; // can't block; the ≤5 delete target
        g.players[1].battle.push(cheap);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤5-cost opponent Digimon was deleted"
        );
    }

    // The inherited delete does NOT fire when the carrier top lacks the [Machine] trait.
    #[test]
    fn inherited_no_delete_without_machine() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &CHEAP, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-050", "T-PLN"])); // NON-[Machine] top
        let mut big = inst(10, &["T-BIG"]);
        big.suspended = true;
        g.players[1].battle.push(big);
        let mut cheap = inst(11, &["T-CHP"]);
        cheap.suspended = true;
        g.players[1].battle.push(cheap);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "no [Machine] on the carrier top → the ≤5-cost Digimon survives"
        );
    }
}
