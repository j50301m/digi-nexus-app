//! ST23-10 Pristimon（プリスティモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie,
//! [Puppet/Glowing Dawn/BEATBREAK], Vaccine.
//! Digivolve: Black Lv.2: Cost 0  + Lv.2 w/[Glowing Dawn] trait: Cost 0

//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[Glowing Dawn] trait: Cost 0
//!         [On Play] By placing 1 card from your hand face down under any of your Tamers with
//!         the [Glowing Dawn] trait, ＜Draw 2＞. (Draw 2 cards from your deck.)
//! Inherited: ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! Security: (none)
//! JA effect: 【登場時】自分の手札1枚を特徴「グローイングドーン」を持つ自分のテイマーの下に
//!            裏向きで置くことで、≪2ドロー≫（自分のデッキからカードを2枚引く）。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st23_10::HAND_PICK;
use crate::decision::prompt::catalog::st23_10::STORE_GATE;
use crate::decision::prompt::catalog::st23_10::STORE_TAMER_PICK;

/// The controller's battle-area Tamers with the [Glowing Dawn] trait (storage targets).
fn gd_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_tamer()
                    && glowing_dawn(&d, &crate::card_query::catalog::st23_10::TRAIT_EXACT_1)
            })
        })
        .map(|inst| inst.iid())
        .collect()
}

// [On Play] By placing 1 hand card face down under a [Glowing Dawn] Tamer, <Draw 2>.
static STORE_THEN_DRAW_TWO_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&STORE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: None,
        card_prompt: &HAND_PICK,
        host: CostPlacementHost::Field {
            candidates: gd_tamers,
            prompt: &STORE_TAMER_PICK,
            auto_single: true,
        },
        cards: CostTamerCards::HandFaceDown,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "ST23-10",
    name: "プリスティモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["グローイングドーン"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::PUPPET,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] By placing 1 card from your hand face down under any of your Tamers with the [Glowing Dawn] trait, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【登場時】自分の手札1枚を特徴「グローイングドーン」を持つ自分のテイマーの下に裏向きで置くことで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【登場時】將我方1張手牌背面朝上放置在我方擁有「灼熱黎明」特徵的馴獸師下面，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【登场时】可将我方1张手牌正面朝下置于我方拥有“光辉黎明”特征的驯兽师最下方，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &STORE_THEN_DRAW_TWO_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GD_TAMER: CardDef = CardDef {
        number: "T-GDT",
        name: "Glowtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &GD_TAMER])
    }

    // Paying the cost: the chosen hand card goes face down under the Tamer (a HIDDEN fact —
    // the hand is private) and 2 cards are drawn.
    #[test]
    fn on_play_pays_stores_hidden_and_draws_two() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(5, &["T-GDT"]));
        g.players[0].hand = vec!["ST23-10".into(), "T-X".into()];
        g.players[0].deck = vec!["T-D1".into(), "T-D2".into()]; // tail = top
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(STORE_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .map(|i| i.stored_facedown().to_vec()),
            Some(vec!["T-X".to_string()])
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-D2".to_string(), "T-D1".to_string()],
            "drew 2 (the placed card left the hand first)"
        );
        assert!(c.players[0].deck.is_empty());
        // A1 hidden-info: the hand-sourced placement fact is count-only (card unnamed).
        assert!(
            e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::DigivolutionAdded {
                    host: CardRef { iid: Some(5), .. },
                    card: CardRef { card: None, .. },
                    ..
                }
            )),
            "the placement event must not name the hand card"
        );
    }

    // §15-7-3: declining the cost does nothing at all.
    #[test]
    fn on_play_decline_does_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(5, &["T-GDT"]));
        g.players[0].hand = vec!["ST23-10".into(), "T-X".into()];
        g.players[0].deck = vec!["T-D1".into(), "T-D2".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-X".to_string()], "no draw");
        assert_eq!(c.players[0].deck.len(), 2);
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| i.stored_facedown().is_empty())
        );
    }

    // No [Glowing Dawn] Tamer: the cost is unpayable — no question at all (§15-7-4).
    #[test]
    fn on_play_without_gd_tamer_asks_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["ST23-10".into(), "T-X".into()];
        g.players[0].deck = vec!["T-D1".into(), "T-D2".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no decision is offered"
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-X".to_string()]);
        assert_eq!(c.players[0].deck.len(), 2, "no draw");
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Blocker);
    }
}
