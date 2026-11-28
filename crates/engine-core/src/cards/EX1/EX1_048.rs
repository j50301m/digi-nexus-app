//! EX1-048 Andromon（アンドロモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine / [Cyborg].
//! Digivolve: Black Lv.4: Cost 3.
//! [Effect] [When Digivolving] You may reveal the top 3 cards of your deck. Add 1 level 6 Digimon card
//!   with [Machine] in its traits among them to your hand. Trash the remaining cards.
//! [Inherited] [Opponent's Turn] While this Digimon has [Machine] in its traits, it gains ＜Blocker＞.
//!   (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack
//!   it instead.)
//! [Security] (none)
//! Q&A:
//!   Q3233 — the `[When Digivolving]` "You may" reveal is optional (you can decline entirely); BUT once
//!   you reveal, you must perform the rest (add + trash) to the best of your ability.

use crate::card_query::catalog::ex1_048 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_048::REVEAL_GATE;

/// A level-6 Digimon card with the [Machine] trait (the "add 1 … among them" predicate).
fn level6_machine_digimon(c: &impl CardTraits) -> bool {
    c.is_digimon_card() && c.is_level(6) && c.matches_trait(&query::TRAIT_EXACT_MACHINE)
}

/// `[When Digivolving]` body: the optional reveal gate (Q3233), then the mandatory add-1 / trash-rest.
fn reveal_add_level6_machine(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&REVEAL_GATE)? {
        return Ok(Outcome::Nothing);
    }
    reveal_add_one_trash_rest(ctx, 3, level6_machine_digimon)
}

/// Inherited `[Opponent's Turn]` ＜Blocker＞ grant: while the CARRIER's top has the [Machine] trait,
/// grant ＜Blocker＞. Reads only a static trait (recursion-safe `DpAndKeyword`).
fn machine_blocker_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::ex1_048::TRAIT_EXACT_MACHINE.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-048",
    name: "アンドロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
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
            "[When Digivolving] You may reveal the top 3 cards of your deck. Add 1 level 6 Digimon card with [Machine] in its traits among them to your hand. Trash the remaining cards.",
            "【進化時】自分のデッキの上から3枚オープンできる。その中の特徴に「マシーン型」を持つLv.6のデジモンカード1枚を手札に加える。残ったカードは破棄する。",
            "【進化時】可以從我方卡組最上面翻開3張卡片。將其中1張擁有「機械型」特徵的Lv.6數碼寶貝卡加入手牌。廢除其餘卡片。",
            "【进化时】可以翻开我方卡组最上方的3张卡牌。将其中1张拥有“机械型”特征的Lv.6数码宝贝卡牌加入手牌，剩余的卡牌丢弃。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_add_level6_machine(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: machine_blocker_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 Black source for the digivolve.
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
    // A Lv.6 [Machine] Digimon (the reveal target).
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
    // A [Machine] Digimon top the inherited box rides under.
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
        g.players[0].hand = vec!["EX1-048".into()];
        // tail = deck top. `.last()` = "T-DRAW" is consumed by the §8-1-3 digivolve draw; the reveal
        // then sees [FILL, FILL, L6M, FILL] whose top-3 (offsets 0..2) = FILL, L6M, FILL.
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

    // Inherited [Opponent's Turn] ＜Blocker＞ granted while the carrier has the [Machine] trait.
    #[test]
    fn inherited_blocker_on_opponent_turn_only() {
        let reg = Registry::new(vec![&CARD, &MACHINE_TOP]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-048", "T-MCH"])); // carrier top = [Machine]
        // Opponent's turn (p0's card, p1's turn) → granted.
        g.turn = 1;
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
        // Your turn → not granted.
        g.turn = 0;
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
}
