//! BT16-051 Dorumon（ドルモン） — Digimon / Black·Purple / Lv.3 / DP 2000 / play 3 /
//!   digivolve Black·Purple 1 from Lv.2 / Rookie / Data / [Beast]·[X Antibody]·[SoC].
//! [Special Digivolution Condition] [Digivolve] [Dorimon]: Cost 0
//! [Effect] [Start of Your Main Phase] By placing 1 [Kosuke Kisakata] from your hand as this Digimon's
//!   bottom digivolution card, until the end of your opponent's turn, this Digimon can't leave the
//!   battle area other than by deletion.
//! [Inherited] [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//! Q&A: Q2642 — "can't leave the battle area other than by deletion" blocks return-to-hand/deck,
//!   place-in-security, AND place-under (anything but deletion). Q2643 — a Digimon reduced to no DP is
//!   STILL trashed by the rule check (this immunity does NOT prevent that; deletion/trash stays open).

use crate::card_query::catalog::bt16_051 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_051::PLACE_GATE;

/// "[Kosuke Kisakata]" — name match, alias-aware.
fn is_kosuke_kisakata(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

static START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
            distinct_numbers: false,
            sources: CostPlacementSources::Zones(CostCardSources::Hand),
            accept: is_kosuke_kisakata,
            count: CostCardCount::Exact(1),
            pick: CostMixedCardPick::Together(&common::CARD_PLACEMENT_PICK),
            host: CostPlacementHost::This,
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantImmunity {
                targets: vec![me],
                immunity: Immunity::NonDeletionLeave,
                duration: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT16-051",
    name: "ドルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Dorimon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("ドリモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Start of Your Main Phase]",
            "【自分のメインフェイズ開始時】",
            "【我方主要階段開始時】",
            "【我方的主要阶段开始时】",
        )),
        text: PromptText::new(
            "[Start of Your Main Phase] By placing 1 [Kosuke Kisakata] from your hand as this Digimon's bottom digivolution card, until the end of your opponent's turn, this Digimon can't leave the battle area other than by deletion.",
            "【自分のメインフェイズ開始時】自分の手札から、「象潟講介」1枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、このデジモンは消滅以外でバトルエリアを離れない。",
            "【我方主要階段開始時】從我方手牌中，將1張「象潟講介」放置在此數碼寶貝的進化元下面，在對方回合結束前，此數碼寶貝除非消滅，否則不會離開戰鬥區。",
            "【我方的主要阶段开始时】可从我方的手牌中，将1张“象泻讲介”置于此数码宝贝的进化源最下方，直到对方的回合结束为止，此数码宝贝不会因消灭以外的方式离开战斗区。",
        ),
    }],
    effects: &[Effect::staged(
        When::StartOf(Phase::Main),
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &START_OF_MAIN_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KOSUKE: CardDef = CardDef {
        number: "BT16-087",
        name: "象潟講介",
        card_type: CardType::Tamer,
        colors: &[Color::Black, Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A host so Dorumon can sit as an inherited (under-top) card.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A driver on p1's side that returns p0's iid 1 to the hand by effect (blocked by the immunity).
    static RETURNER: CardDef = CardDef {
        number: "T-RET",
        name: "Returnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(1),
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

    // [Start of Your Main Phase]: place [Kosuke Kisakata] from hand under self (bottom) → self gains
    // NonDeletionLeave immunity.
    #[test]
    fn start_main_places_kosuke_and_grants_immunity() {
        let reg = Registry::new(vec![&CARD, &KOSUKE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase → Main, firing [Start of Your Main Phase]
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-051"]));
        g.players[0].hand = vec!["BT16-087".into()];
        let mut e = Engine::new(g, &reg);
        // Advance to the main phase to fire [Start of Your Main Phase].
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            )); // accept the place-under gate
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("self");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("BT16-087"),
            "Kosuke placed at the bottom"
        );
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::NonDeletionLeave)),
            "self gained NonDeletionLeave immunity (can't leave other than deletion)"
        );
    }

    // The immunity blocks an opponent return-to-hand effect (a non-deletion leave Q2642 lists).
    #[test]
    fn immunity_blocks_opponent_return() {
        let reg = Registry::new(vec![&CARD, &KOSUKE, &RETURNER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — they try to return our Dorumon
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // Dorumon already carries the immunity (Kosuke placed under it). On the opponent's CURRENT turn
        // "until the end of their turn" = `Duration::ThisTurn`.
        let mut me = inst(1, &["BT16-087", "BT16-051"]);
        me.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::NonDeletionLeave),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(2, &["T-RET"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Dorumon stayed on the field — the return was blocked by NonDeletionLeave immunity"
        );
    }

    // inherited [All Turns] +1000 DP.
    #[test]
    fn inherited_plus_1000() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-051", "T-HOST"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "4000 + 1000 (inherited)"
        );
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("ドリモン"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 0);
    }
}
