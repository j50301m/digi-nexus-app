//! ST24-02 Gaomon（ガオモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beast][DATA SQUAD],
//! Data, rarity C.
//! Digivolve: Blue Lv.2: Cost 0 (DB colour line) + Lv.2 w/[DATA SQUAD] trait: Cost 0
//!            (the [Special Digivolution Condition] trait line — both listed per the
//!            資料勘誤 precedent: the lines are parallel, M1 dedups the equal cost).
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[DATA SQUAD] trait: Cost 0
//!         [On Play] By placing 1 card from your hand face down under any of your Tamers with
//!         the [DATA SQUAD] trait, ＜Draw 2＞. (Draw 2 cards from your deck.)
//! Inherited: [When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞.
//!            (Draw 1 card from your deck.)
//! Security: (none)
//! JA effect: 【登場時】自分の手札1枚を特徴「セイバーズ」を持つ自分のテイマーの下に裏向きで
//!            置くことで、≪2ドロー≫（自分のデッキからカードを2枚引く）。
//! JA inherited: 【アタック時】[ターン1回]自分の手札が7枚以下なら、≪1ドロー≫（自分のデッキから
//!               カードを1枚引く）。
//!
//! - The ST23-10 Pristimon [On Play] box word-for-word (en AND ja), only the Tamer trait
//!   differs. ja 「…置くことで、≪2ドロー≫」 = §15-7 optional processing condition: a labeled
//!   yes/no gate (the by-cost), then both picks mandatory (§15-7-2). The cost needs a hand
//!   card AND a [DATA SQUAD] Tamer; unpayable ⇒ the whole box is skipped silently (§15-7-4).
//! - ANY hand card qualifies (the trait condition is on the TAMER, not the placed card).
//! - The hand is private, so the placement op emits a count-only hidden fact (A1
//!   hidden-info: publicity follows the source). Op order keeps §15-7 cost-first:
//!   `[PlaceUnderTamerFacedownFromHand, Draw 2]`.
//! - Inherited: "If your hand has 7 or fewer cards" reads the LIVE hand at activation
//!   (§15-8-3-9); the draw is MANDATORY (no gate). 8+ cards ⇒ `Outcome::Nothing`, and the
//!   [Once Per Turn] is NOT spent (only a run that produces ops marks §15-14-1).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st24_02::HAND_PICK;
use crate::decision::prompt::catalog::st24_02::STORE_GATE;
use crate::decision::prompt::catalog::st24_02::STORE_TAMER_PICK;

/// The controller's battle-area Tamers with the [DATA SQUAD] trait (storage targets).
fn ds_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_tamer() && data_squad(&d, &crate::card_query::catalog::st24_02::TRAIT_EXACT_1)
            })
        })
        .map(|inst| inst.iid())
        .collect()
}

// [On Play] By placing 1 hand card face down under a [DATA SQUAD] Tamer, <Draw 2>.
static STORE_THEN_DRAW_TWO_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&STORE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: None,
        card_prompt: &HAND_PICK,
        host: CostPlacementHost::Field {
            candidates: ds_tamers,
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

// Inherited [When Attacking] [Once Per Turn]: if your hand has 7 or fewer cards, <Draw 1>.
fn inherited_attack_draw(ctx: &Ctx) -> RunResult {
    let hand_ok = ctx.game.hand_len(ctx.controller) <= 7;
    if !hand_ok {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST24-02",
    name: "ガオモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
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
            traits: &["セイバーズ"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::DATA_SQUAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【アタック時】[ターン1回]自分の手札が7枚以下なら、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【攻擊時】［每回合1次］若我方手牌在7張卡片以下，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【攻击时】[每回合1次]若我方持有的手牌不多于7张，则《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
        EffectText {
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
                "[On Play] By placing 1 card from your hand face down under any of your Tamers with the [DATA SQUAD] trait, ＜Draw 2＞. (Draw 2 cards from your deck.)",
                "【登場時】自分の手札1枚を特徴「セイバーズ」を持つ自分のテイマーの下に裏向きで置くことで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
                "【登場時】將我方1張手牌背面朝上放置在我方擁有「拯救隊」特徵的馴獸師下面，《2抽》（從我方的卡組中抽取2張卡片）。",
                "【登场时】可将我方1张手牌正面朝下置于我方拥有“拯救队”特征的驯兽师最下方，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &STORE_THEN_DRAW_TWO_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DS_TAMER: CardDef = CardDef {
        number: "T-DST",
        name: "Squadtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A yellow Lv.2 [DATA SQUAD] — satisfies ONLY the trait line (not the blue colour line).
    static DS2: CardDef = CardDef {
        number: "T-DS2",
        name: "Squadbabymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A blue Lv.4 carrier for the inherited box.
    static B4: CardDef = CardDef {
        number: "T-B4",
        name: "Bluefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &DS_TAMER, &DS2, &B4, &FILLER])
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
        g.players[0].battle.push(inst(5, &["T-DST"]));
        g.players[0].hand = vec!["ST24-02".into(), "T-X".into()];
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
        g.players[0].battle.push(inst(5, &["T-DST"]));
        g.players[0].hand = vec!["ST24-02".into(), "T-X".into()];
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

    // No [DATA SQUAD] Tamer: the cost is unpayable — no question at all (§15-7-4).
    #[test]
    fn on_play_without_ds_tamer_asks_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["ST24-02".into(), "T-X".into()];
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

    // The [Special Digivolution Condition] trait line: a YELLOW Lv.2 with [DATA SQUAD]
    // digivolves into Gaomon for the trait line's cost 0 (the blue line does not accept it).
    #[test]
    fn digivolves_via_trait_line_for_zero() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-DS2"])];
        g.players[0].hand = vec!["ST24-02".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        // One satisfied line (cost 0) → forced choice, no [On Play] (digivolving ≠ playing).
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-DS2", "ST24-02"],
            "digivolved via the trait line"
        );
        assert_eq!(c.memory, 5, "the trait line costs 0");
        assert_eq!(c.players[0].hand.len(), 1, "the §8-1-3 digivolve draw");
    }

    // Inherited [When Attacking] [Once Per Turn]: hand ≤ 7 → a mandatory draw; the second
    // attack the same turn draws nothing (the OPT key is spent).
    #[test]
    fn inherited_draws_once_per_turn_when_hand_small() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST24-02", "T-B4"])];
        g.players[0].hand = vec!["T-FILL".into(); 3];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 4, "drew 1 (3 + 1)");
        // Second attack the same turn: unsuspend by hand — the OPT is already spent.
        let mut g2 = e.committed().clone();
        if let Some(host) = g2.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            host.suspended = false;
        }
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(
            e2.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(
            e2.committed().players[0].hand.len(),
            4,
            "[Once Per Turn] — no second draw"
        );
    }

    // 8+ cards in hand: the condition fails — no draw, and the OPT is NOT spent.
    #[test]
    fn inherited_does_not_draw_with_a_big_hand() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST24-02", "T-B4"])];
        g.players[0].hand = vec!["T-FILL".into(); 8];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 8, "no draw at 8 cards");
    }
}
