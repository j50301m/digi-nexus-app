//! EX10-036 Magneticdramon（マグネティックドラモン） — Digimon / Black / Lv.7 / DP 14000 / play cost 14 / Mega / Virus /
//!   [Rock Dragon]/[LIBERATOR].
//! Digivolve: Black Lv.6: Cost 4 (printed same-colour cost-area line).
//!   [Special Digivolution Condition] [Digivolve] While you have [Close], [Proganomon]: Cost 6.
//! [Effect]
//!   ＜Fragment《3》＞ (When this Digimon would be deleted, by trashing any 3 of its digivolution
//!     cards, it isn't deleted.)
//!   [When Digivolving] [When Attacking] By trashing 3 [Mineral] or [Rock] trait cards from any of
//!     your Digimon's digivolution cards, delete 1 of your opponent's Digimon and trash their top
//!     security card.
//!   [When Digivolving] [When Attacking] [Once Per Turn] By placing 3 [Mineral] or [Rock] trait cards
//!     from your trash as this Digimon's bottom digivolution cards, it unsuspends.
//!   (Rule) Trait: Has [Mineral] Type.
//! [Inherited] (none — a Lv.7 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q5112 — the two [When Digivolving]/[When Attacking] effects trigger SIMULTANEOUSLY; the player
//!           chooses the activation order.
//!   Q5113 — the 1st effect's "by trashing 3" cost is ALL-OR-NOTHING: you cannot trash just 1; the
//!           condition requires trashing the specified number (3). Modeled: only offered with ≥3
//!           candidates; a flat cross-stack pick of exactly 3.
//!   Q5114 — the 1st effect's cost may trash a total of 3 digivolution cards from MULTIPLE DIFFERENT
//!           Digimon of yours (cross-stack, EX8-055 template).
//!   Q5115 — the 2nd effect's "by placing 3" cost is ALL-OR-NOTHING: you cannot place just 1; the
//!           condition requires placing the specified number (3). Modeled: only offered with ≥3
//!           [Mineral]/[Rock] trash cards; a pick of exactly 3.
//!
//! References: §15-4, §15-7, §15-7-4, §16-37.

use crate::card_query::catalog::ex10_036 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_036::DELETE_PICK;
use crate::decision::prompt::catalog::ex10_036::PLACE_GATE;
use crate::decision::prompt::catalog::ex10_036::PLACE_PICK;
use crate::decision::prompt::catalog::ex10_036::TRASH3_GATE;
use crate::decision::prompt::catalog::ex10_036::TRASH3_PICK;

/// Whether `d` carries the [Mineral] or [Rock] trait.
fn is_mineral_or_rock(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex10_036::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex10_036::TRAIT_EXACT_2.matches(&d)
}

/// "you have [Close]" — a battle-area card (Digimon or Tamer) named exactly "Close" (alias-aware).
fn is_close(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1)
}
fn has_close(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| is_close(d))
}

/// effect[0]/[1] `[When Digivolving]`/`[When Attacking]`: by trashing 3 [Mineral]/[Rock] dv cards
/// from any of your Digimon, delete 1 opp Digimon and trash their top security card.
static TRASH3_DELETE_AND_TRASH_SECURITY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH3_GATE),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| ctx.all_digimons(Filter::your_digimon()),
        accept: Some(|d| is_mineral_or_rock(&d)),
        count: CostCardCount::Exact(3),
        prompt: &TRASH3_PICK,
        auto_all: false,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        let mut ops: Vec<Op> = Vec::new();
        // "delete 1 of your opponent's Digimon" (if any) + "trash their top security card".
        if let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)?
        {
            ops.push(Op::Delete { iid: target });
        }
        ops.push(Op::TrashSecurityTop {
            player: 1 - p,
            n: 1,
        });
        Ok(Outcome::Sequence(ops))
    }),
});

/// effect[2]/[3] `[When Digivolving]`/`[When Attacking][OPT]`: by placing 3 [Mineral]/[Rock] cards
/// from your trash as this Digimon's bottom dv cards, it unsuspends.
const PLACE3_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
            host: CostPlacementHost::This,
            accept: |d| is_mineral_or_rock(&d),
            count: CostCardCount::Exact(3),
            auto_all: true,
            prompt: &PLACE_PICK,
            below_top: false,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-036",
    name: "マグネティックドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(6),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ROCK_DRAGON, crate::TypeTrait::LIBERATOR],
    rule_traits: &["鉱物型"], // (Rule) Trait: Has [Mineral] Type.
    properties: &[Property::Fragment { count: 3 }],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("プロガノモン"), // bare "[Proganomon]" — exact-name (alias-aware)
        from_name_contains: None,
        from_pred: None,
        cost: 6,
        condition: has_close, // "While you have [Close]"
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "trash-sources-remove",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] By trashing 3 [Mineral] or [Rock] trait cards from any of your Digimon's digivolution cards, delete 1 of your opponent's Digimon and trash their top security card.",
                "【進化時】【アタック時】自分のデジモンの進化元から、特徴に「鉱物型」/「鉱石型」を持つカード3枚を破棄することで、相手のデジモン1体を消滅させ、相手のセキュリティを上から1枚破棄する。",
                "【進化時】【攻擊時】從我方數碼寶貝的進化元中，廢除3張擁有「礦物型」/「礦石型」特徵的卡片，並消滅對方1隻數碼寶貝、從對方安全區最上面廢除1張卡片。",
                "【进化时】【攻击时】可从我方数码宝贝的进化源中，丢弃3张拥有“矿物型”/“矿石型”特征的卡牌，并消灭对方的1只数码宝贝，且丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "place-sources-unsuspend",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By placing 3 [Mineral] or [Rock] trait cards from your trash as this Digimon's bottom digivolution cards, it unsuspends.",
                "【進化時】【アタック時】[ターンに1回]自分のトラッシュから、特徴に「鉱物型」/「鉱石型」を持つカード3枚をこのデジモンの進化元の下に置くことで、このデジモンをアクティブにする。",
                "【進化時】【攻擊時】［每回合1次］從我方廢卡區中，將3張擁有「礦物型」/「礦石型」特徵的卡片放置在此數碼寶貝的進化元下面，並將此數碼寶貝置為活動狀態。",
                "【进化时】【攻击时】[每回合1次]可从我方的废弃区中，将3张拥有“矿物型”/“矿石型”特征的卡牌置于此数码宝贝的进化源最下方，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: {
        static BOX_0: StagedEffectBox = StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &PLACE3_UNSUSPEND_STAGES,
        };
        &[
            // [0]/[1] [When Digivolving]/[When Attacking]: trash 3 → delete opp + trash opp top security.
            Effect::staged(
                When::WhenDigivolving,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &TRASH3_DELETE_AND_TRASH_SECURITY_STAGES,
                },
            ),
            Effect::staged(
                When::WhenAttacking,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &TRASH3_DELETE_AND_TRASH_SECURITY_STAGES,
                },
            ),
            // [2]/[3] [When Digivolving]/[When Attacking][OPT]: place 3 from trash → unsuspend.
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MIN4: CardDef = CardDef {
        number: "T-MIN4",
        name: "Mineralmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    static ROCK3: CardDef = CardDef {
        number: "T-RCK3",
        name: "Rockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static CLOSE: CardDef = CardDef {
        number: "T-CLOSE",
        name: "クローズ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    // The Black Lv.6 source the printed cost-4 line accepts. No [Mineral]/[Rock] trait, so it never
    // joins the trash-3 candidate pool.
    static LV6: CardDef = CardDef {
        number: "T-LV6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 7);
        assert_eq!(CARD.digivolve.len(), 1, "the printed Black Lv.6 line");
        assert!(CARD.properties.contains(&Property::Fragment { count: 3 }));
        assert!(CARD.rule_traits.contains(&"鉱物型"), "(Rule) [Mineral]");
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"リベレイター")
        );
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        assert_eq!(CARD.conditional_digivolve_from[0].cost, 6);
        assert_eq!(CARD.effects.len(), 4);
    }

    // SDC condition: `has_close` reads whether a [Close] card is on the controller's field.
    #[test]
    fn conditional_line_gated_on_close() {
        let reg = Registry::new(vec![&CARD, &CLOSE]);
        let mut g = base_game();
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, crate::Iid::MAX, 0);
        assert!(!has_close(&pctx), "no [Close] → the alt line is off");
        g.players[0].battle.push(inst(1, &["T-CLOSE"], false));
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, crate::Iid::MAX, 0);
        assert!(
            has_close(&pctx),
            "a [Close] on the field → the alt line is live"
        );
    }

    /// Registry + a p0 turn-5 board for every engine test below.
    fn reg() -> Registry {
        Registry::new(vec![&CARD, &MIN4, &ROCK3, &PLAIN, &OPP, &CLOSE, &LV6])
    }

    // A digivolution card that bars effects from trashing it (the [X Antibody]
    // inherited clause shape, `UnderCardGuard::NameIs`), named so it still counts as a candidate.
    static GUARDED_UNDER: CardDef = CardDef {
        number: "T-GRD",
        name: "Guardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROCK],
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                    &const { crate::NameRef::test_exact("Guardmon") },
                ))]
            }),
        }],
        ..CardDef::EMPTY
    };

    // §15-7-2 / §15-7-3 (Q2006 / Q1923): one of the three chosen digivolution cards is
    // guarded, so the "by trashing 3" cost is only performed in part ⇒ NEITHER the deletion nor
    // the security trash happens.
    #[test]
    fn an_unpayable_fixed_cost_is_skipped_before_asking() {
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(
            1,
            &["T-MIN4", "T-RCK3", "T-GRD", "T-PLN", "T-LV6"],
            false,
        ));
        g.players[0].hand = vec!["EX10-036".into()];
        g.players[0].deck = vec!["T-PLN".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].security = vec!["T-OPP".into(), "T-OPP".into()];
        let reg = Registry::new(vec![
            &CARD,
            &MIN4,
            &ROCK3,
            &PLAIN,
            &OPP,
            &CLOSE,
            &LV6,
            &GUARDED_UNDER,
        ]);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // Only the ordering of the two triggered boxes remains.
            &[Answer::Number(2)],
        );
        let c = e.committed();
        assert!(c.players[0].trash.is_empty());
        assert_eq!(c.players[0].battle[0].stack().len(), 6);
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack().iter().any(|x| x == "T-GRD")),
            "the guarded digivolution card stayed in the stack"
        );
        assert!(
            !c.players[1].battle.is_empty(),
            "§15-7-4: the impossible cost is not offered"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "no payment means no security trash"
        );
    }

    // effect[0] [When Digivolving]: the 3 chosen [Mineral]/[Rock] digivolution cards leave the
    // stack, an opponent Digimon is deleted, and their top security card is trashed.
    #[test]
    fn trash_three_deletes_and_trashes_security() {
        let mut g = base_game();
        g.memory = 10;
        // A Black Lv.6 top over 3 eligible under-cards (0,1,2) and one plain (3).
        g.players[0].battle.push(inst(
            1,
            &["T-MIN4", "T-RCK3", "T-RCK3", "T-PLN", "T-LV6"],
            false,
        ));
        g.players[0].hand = vec!["EX10-036".into()];
        g.players[0].deck = vec!["T-PLN".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].security = vec!["T-OPP".into(), "T-OPP".into()];
        // Trash is empty, so the OTHER [When Digivolving] box (place 3 from trash) is off and only
        // this one is pending — no §15-4-3 ordering question.
        let reg = reg();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Indices(vec![0, 1, 2]), // §15-7-4 activation gate
                Answer::Indices(vec![0, 1, 2]),
                Answer::Iids(vec![10]),
                // Paying this cost puts 3 [Mineral]/[Rock] cards INTO the trash, which makes the
                // other box payable (Q5112 — both boxes trigger together); decline it.
                Answer::Bool(false),
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("マグネティックドラモン");
        assert_eq!(
            me.stack(),
            vec![
                "T-PLN".to_string(),
                "T-LV6".to_string(),
                "EX10-036".to_string()
            ],
            "exactly the 3 chosen [Mineral]/[Rock] cards left the stack"
        );
        assert!(c.players[1].battle.is_empty(), "the opponent Digimon died");
        assert_eq!(c.players[1].security.len(), 1);
        assert_eq!(c.memory, 10 - 4);
    }

    // effect[1]: the same body off the [When Attacking] timing.
    #[test]
    fn when_attacking_trashes_three_deletes_and_trashes_security() {
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-MIN4", "T-RCK3", "T-RCK3", "EX10-036"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the delete target
        g.players[1].battle.push(inst(11, &["T-OPP"], true)); // the attack target
        g.players[1].security = vec!["T-OPP".into(), "T-OPP".into()];
        let reg = reg();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(11),
            },
            &[
                Answer::Number(2),
                Answer::Indices(vec![0, 1, 2]), // §15-7-4 activation gate
                Answer::Indices(vec![0, 1, 2]),
                Answer::Iids(vec![10]),
                // Paying this cost puts 3 [Mineral]/[Rock] cards INTO the trash, which makes the
                // other box payable (Q5112 — both boxes trigger together); decline it.
                Answer::Bool(false),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.is_empty(),
            "iid 10 was deleted by the effect, iid 11 lost the 14000 battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the security loss is the effect's, not a check — a Digimon attack checks none"
        );
    }

    // Q5113 all-or-nothing: with only 2 eligible under-cards the cost is unpayable, so the box asks
    // nothing and neither the delete nor the security trash happens.
    #[test]
    fn no_effect_with_only_two_eligible() {
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-MIN4", "T-RCK3", "T-PLN", "EX10-036"], false));
        g.players[1].battle.push(inst(11, &["T-OPP"], true));
        g.players[1].security = vec!["T-OPP".into()];
        let reg = reg();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(11),
            },
            &[Answer::Number(2)],
        );
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 1, "no security was trashed");
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("マグネティックドラモン");
        assert_eq!(me.stack().len(), 4, "no digivolution card was trashed");
    }

    // §15-7-4: the "by trashing 3" cost is offered as a labeled gate, and declining it trashes
    // nothing, deletes nothing and leaves the opponent's security alone.
    #[test]
    fn declining_the_trash_gate_pays_nothing() {
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-MIN4", "T-RCK3", "T-RCK3", "EX10-036"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OPP"], true)); // the attack target
        g.players[1].security = vec!["T-OPP".into(), "T-OPP".into()];
        let reg = reg();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(11),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&TRASH3_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&TRASH3_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the cost was offered as a labeled gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(4),
            "declined — no digivolution card was trashed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "declined — nothing was deleted by the effect"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "declined — no security was trashed"
        );
    }

    // effect[2] [When Digivolving][OPT]: 3 [Mineral]/[Rock] trash cards become the BOTTOM
    // digivolution cards and this Digimon unsuspends.
    #[test]
    fn place_three_unsuspends() {
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-LV6"], true)); // suspended; one non-eligible under-card
        g.players[0].hand = vec!["EX10-036".into()];
        g.players[0].deck = vec!["T-PLN".into()];
        g.players[0].trash = vec![
            "T-MIN4".into(),
            "T-RCK3".into(),
            "T-RCK3".into(),
            "T-PLN".into(),
        ];
        let reg = reg();
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2), Answer::Indices(vec![0, 1, 2])],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("マグネティックドラモン");
        assert!(!me.suspended, "it unsuspended");
        assert_eq!(me.stack().len(), 5);
        assert_eq!(
            &me.stack()[3..],
            &["T-LV6".to_string(), "EX10-036".to_string()],
            "the 3 placed cards went UNDER everything (bottom digivolution cards)"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLN".to_string()],
            "only the non-[Mineral]/[Rock] card was left behind"
        );
    }

    // effect[3]: the same body off [When Attacking] — declaring the attack suspends this Digimon,
    // and the effect stands it back up.
    #[test]
    fn when_attacking_place_three_unsuspends() {
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-LV6", "EX10-036"], false));
        g.players[0].trash = vec!["T-MIN4".into(), "T-RCK3".into(), "T-RCK3".into()];
        g.players[1].battle.push(inst(11, &["T-OPP"], true));
        let reg = reg();
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(11),
            },
            &[Answer::Number(2), Answer::Indices(vec![0, 1, 2])],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("マグネティックドラモン");
        assert!(
            !me.suspended,
            "the attack suspended it; the effect unsuspended it again"
        );
        assert_eq!(me.stack().len(), 5);
        assert!(c.players[0].trash.is_empty());
    }

    // Q5115 all-or-nothing: only 2 [Mineral]/[Rock] trash cards → nothing is asked, nothing placed.
    #[test]
    fn no_place_with_only_two_trash() {
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-LV6", "EX10-036"], false));
        g.players[0].trash = vec!["T-MIN4".into(), "T-RCK3".into(), "T-PLN".into()];
        g.players[1].battle.push(inst(11, &["T-OPP"], true));
        let reg = reg();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(11),
            },
            &[Answer::Number(2)],
        );
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 3, "nothing was placed");
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("マグネティックドラモン");
        assert!(
            me.suspended,
            "it stayed suspended from declaring the attack"
        );
    }

    // `conditional_digivolve_from`, actually taken: the alternate line is a claim about a real
    // digivolution, so it is proved by completing one. The source is named right but fails every
    // printed requirement, so the line that got paid can only be this one — and the gate card is on
    // the board, because without it the line is not offered at all.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "プロガノモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static COND_GATE: CardDef = CardDef {
            number: "T-CGATE",
            name: "クローズ",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_GATE, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].battle.push(field(2, "T-CGATE")); // the "while you have …" gate
        g.players[0].hand = vec!["EX10-036".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2)],
        );
        let c = e.committed();
        assert_eq!(c.memory, 12 - 6, "the cost-6 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX10-036"),
            "digivolved onto the source"
        );
    }
}
