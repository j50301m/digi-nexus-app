//! BT17-054 Trailmon（トレイルモン） — Digimon / Black / Lv.4 / DP 4000 / play 5 / Champion / Data / [Machine].
//! Digivolve: Black Lv.3: Cost 2.
//! [Effect] [On Play] Reveal the top 3 cards of your deck. Add 1 Tamer card or 1 Digimon card with the
//!   [Machine] trait among them to the hand. Trash the rest.
//! [Inherited] [Your Turn] While this Digimon has the [Machine] trait, it gains ＜Collision＞.
//! [Security] (none)

use crate::card_query::catalog::bt17_054 as query;
use crate::cards::prelude::*;

/// A Tamer card OR a [Machine]-trait Digimon card (the "add 1 … among them" predicate).
fn tamer_or_machine_digimon(c: &impl CardTraits) -> bool {
    c.is_tamer_card() || (c.is_digimon_card() && c.matches_trait(&query::TRAIT_EXACT_MACHINE))
}

fn on_play(ctx: &Ctx) -> RunResult {
    reveal_add_one_trash_rest(ctx, 3, tamer_or_machine_digimon)
}

/// Inherited `[Your Turn]` ＜Collision＞ grant: while the CARRIER's top has the [Machine] trait, grant
/// ＜Collision＞. Reads only a static trait (recursion-safe `DpAndKeyword`).
fn inherited_collision_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt17_054::TRAIT_EXACT_MACHINE.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-054",
    name: "トレイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 3 cards of your deck. Add 1 Tamer card or 1 Digimon card with the [Machine] trait among them to the hand. Trash the rest.",
            "【登場時】自分のデッキの上から3枚オープンする。その中のテイマーカードか特徴に「マシーン型」を持つデジモンカード1枚を手札に加える。残りは破棄する。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張馴獸師卡或擁有「機械型」特徴的數碼寶貝卡加入手牌。廢除其餘卡片。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张驯兽师卡牌或1张拥有“机械型”特征的数码宝贝卡牌加入手牌。剩余的卡牌丢弃。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_collision_condition,
            grants: &[Modifier::Keyword(Property::Collision)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MACHINE_DGM: CardDef = CardDef {
        number: "T-MCH",
        name: "マッハモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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

    // [On Play]: reveal 3, add the [Machine] Digimon to hand, trash the rest.
    #[test]
    fn on_play_reveals_and_adds_machine() {
        let reg = Registry::new(vec![&CARD, &MACHINE_DGM, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT17-054".into()];
        // Top 3 (offset 0 = the tail): FILL, MCH, FILL.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-MCH".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The reveal-add candidate list is filtered to the [Machine]/Tamer card(s) — pick
                // index 0 (the only candidate here).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MCH"),
            "the [Machine] Digimon was added to the hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the rest was trashed"
        );
    }

    // Inherited [Your Turn] ＜Collision＞ granted while the carrier has the [Machine] trait.
    #[test]
    fn inherited_grants_collision_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &MACHINE_DGM]);
        let mut g = Game::new();
        g.turn = 0; // controller p0's turn
        g.phase = Phase::Main;
        g.next_iid = 50;
        // Trailmon buried under a [Machine] Digimon → carrier top has [Machine] → ＜Collision＞ granted.
        g.players[0].battle.push(inst(1, &["BT17-054", "T-MCH"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Collision,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Collision));
    }

    // The ＜Collision＞ grant is [Your Turn] only — not on the opponent's turn.
    #[test]
    fn collision_only_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &MACHINE_DGM]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-054", "T-MCH"]));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Collision));
    }
}
