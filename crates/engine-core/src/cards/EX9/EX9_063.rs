//! EX9-063 Digitamamon（デジタマモン） — Purple Digimon, Lv.5, DP 8000, play cost 8, Ultimate, Perfect/DM/Ver.4,
//! Data.
//! Digivolve: Purple cost 4 from Lv.4.
//! [Special Digivolution Condition] [Digivolve] [Nanimon]: Cost 3 / Lv.4 w/[DM] trait: Cost 4.
//! Effect: When any of your [Ver.4] trait Digimon would digivolve into this card, for each of their
//!         face-down digivolution cards, reduce the digivolution cost by 1.
//!         ＜Scapegoat＞
//!         [When Digivolving] [When Attacking] [Once Per Turn] By trashing this Digimon's bottom
//!         face-down digivolution card, you may play 1 play cost 4 or lower [DM] trait Digimon card
//!         from your trash without paying the cost.
//! Inherited: ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this
//!            Digimon gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)
//! Security: (none)
//!
//! Q&A references: Q3663.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_063::PLAY_GATE;
use crate::decision::prompt::catalog::ex9_063::PLAY_PICK;

/// effect[0]: a [Ver.4] source digivolving into this card reduces the cost by its face-down count.
fn cost_reduce_ver4(ctx: &IncomingDigivolutionCtx) -> RunResult {
    common::cost_reduce_per_facedown_by_trait(
        ctx,
        &crate::card_query::catalog::ex9_063::TRAIT_EXACT_2,
    )
}

/// "play cost 4 or lower [DM] trait Digimon card" — the trash play filter.
fn dm_digimon_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex9_063::TRAIT_EXACT_1.matches(&d)
        && d.is_play_cost_at_most(4)
}

/// The play cost 4 or lower [DM] Digimon cards in your trash, with their trash indices.
fn play_candidates(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(dm_digimon_le4))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// effect[1] `[When Digivolving][When Attacking][OPT]`: by trashing this Digimon's bottom face-down
/// digivolution card, you may play 1 play cost 4 or lower [DM] Digimon from your trash free.
static TRASH_FACEDOWN_PLAY_DM_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLAY_GATE),
    payment: CostPlan::One(CostPart::TrashBottomFacedown {
        host: CostPlacementHost::This,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        // §15-7-2 / §15-8-3-7 (Q3663): the trash is read, and chosen from, on the post-cost
        // board — the face-down card the cost just trashed is an ordinary candidate there.
        let cands = play_candidates(ctx);
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&(index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX9-063",
    name: "デジタマモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Nanimon]: Cost 3.
        DigivolveReq {
            name_exact: Some("ナニモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[DM] trait: Cost 4.
        DigivolveReq {
            level: Some(4),
            cost: 4,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::PERFECT,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_4,
    ],
    properties: &[Property::Scapegoat],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By trashing this Digimon's bottom face-down digivolution card, you may play 1 play cost 4 or lower [DM] trait Digimon card from your trash without paying the cost.",
                "【進化時】【アタック時】[ターンに1回]このデジモンの裏向きの進化元を下から1枚破棄することで、自分のトラッシュから、特徴に「DM」を持つ登場コスト4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】【攻擊時】［每回合1次］從下面廢除此數碼寶貝背面朝上的進化元卡1張，從我方廢卡區中，1張擁有「DM」特徵登場消耗值4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】【攻击时】[每回合1次]可丢弃此数码宝贝最下方的1张正面朝下的进化源，并可以从我方的废弃区中，不支付费用登场1张拥有“DM”特征且登场费用不高于4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When any of your [Ver.4] trait Digimon would digivolve into this card, for each of their face-down digivolution cards, reduce the digivolution cost by 1.",
                "特徴に「Ver.4」を持つ自分のデジモンがこのカードに進化するとき、そのデジモンの裏向きの進化元1枚ごとに、支払う進化コスト-1。",
                "我方擁有「Ver.4」特徵的數碼寶貝進化成這張卡片時，該數碼寶貝每有1張背面朝上的進化元卡，耗費進化消耗值-1。",
                "当我方拥有“Ver.4”特征的数码宝贝将要进化成此卡牌时，该数码宝贝每持有1张正面朝下的进化源，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        // "When any of your [Ver.4] Digimon would digivolve into this card, reduce the cost per
        // face-down dvc" — off-field reducer on this card.
        Effect::incoming_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| cost_reduce_ver4(ctx),
        }),
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TRASH_FACEDOWN_PLAY_DM_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Alliance)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A play-cost-4 [DM] Digimon (playable from trash).
    static DM4: CardDef = CardDef {
        number: "T-DM4",
        name: "Dm4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    // A play-cost-5 [DM] Digimon (over cost 4 → not a candidate).
    static DM5: CardDef = CardDef {
        number: "T-DM5",
        name: "Dm5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    // The [Ver.4] source that digivolves into this card (for the cost-reduce test).
    static VER4_SRC: CardDef = CardDef {
        number: "T-V4",
        name: "Ver4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DM, crate::TypeTrait::VER_4],
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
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

    // [When Attacking]: with a bottom face-down card + a cost-4 [DM] in trash, opting in pays the
    // trash cost and plays the trash [DM] free.
    #[test]
    fn when_attacking_trashes_facedown_then_plays_dm_from_trash() {
        let reg = Registry::new(vec![&CARD, &DM4, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        let mut me = inst(1, &["EX9-063"]);
        me.set_facedown_digivolution(vec!["T-UNDER".into()]); // a bottom face-down card to trash (cost)
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-DM4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Bool(true),
                Answer::Indices(vec![0]), // play candidate #0 (= DM4, the only one)
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the board");
        assert!(
            me.facedown_digivolution().is_empty(),
            "pays the trash-bottom-facedown cost"
        );
        // T-DM4 left the trash (played); the just-trashed T-UNDER (the facedown cost) lands there.
        assert_eq!(c.players[0].trash, vec!["T-UNDER".to_string()]);
        let tops: Vec<Option<&str>> = c.players[0]
            .battle
            .iter()
            .map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert!(
            tops.contains(&Some("T-DM4")),
            "the cost-4 [DM] was played free from the trash, got {tops:?}"
        );
    }

    // Q3663: with NO ≤cost-4 [DM] in the trash yet, the face-down card the cost trashes may be one —
    // the gate must be offered, and that card is then the play candidate.
    #[test]
    fn facedown_card_paid_as_cost_is_itself_the_play_candidate() {
        let reg = Registry::new(vec![&CARD, &DM4, &DM5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        let mut me = inst(1, &["EX9-063"]);
        me.set_facedown_digivolution(vec!["T-DM4".into()]); // the cost card IS the candidate
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-DM5".into()]; // cost 5 → not a candidate
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Bool(true),
                Answer::Indices(vec![0]), // the only candidate: the card just trashed as the cost
            ],
        );
        let c = e.committed();
        let tops: Vec<Option<&str>> = c.players[0]
            .battle
            .iter()
            .map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert!(
            tops.contains(&Some("T-DM4")),
            "the face-down card trashed as the cost was played from the trash, got {tops:?}"
        );
    }

    // No bottom face-down card ⇒ the cost is unpayable ⇒ the box does nothing (never even asks).
    #[test]
    fn no_facedown_skips_the_box() {
        let reg = Registry::new(vec![&CARD, &DM4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX9-063"])); // no face-down dvc
        g.players[0].trash = vec!["T-DM4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert_eq!(
            e.committed().players[0].trash,
            vec!["T-DM4".to_string()],
            "nothing was trashed or played"
        );
    }

    // Declining the gate pays NOTHING (the face-down card is not trashed).
    #[test]
    fn declining_the_play_keeps_the_paid_cost() {
        let reg = Registry::new(vec![&CARD, &DM4, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        let mut me = inst(1, &["EX9-063"]);
        me.set_facedown_digivolution(vec!["T-UNDER".into()]);
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-DM4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true), Answer::Indices(vec![])], // decline the optional play after paying the cost
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still on the board")
                .facedown_digivolution()
                .len(),
            0,
            "declining the optional play does not return the paid face-down card"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-UNDER".to_string())
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-DM4".to_string())
        );
    }

    // effect[0]: a [Ver.4] source with 2 face-down cards digivolving INTO this card reduces the cost
    // by 2 (`ReduceDigivolveCost(2)`) — paid 4 − 2 = 2.
    #[test]
    fn ver4_source_reduces_cost_by_facedown_count() {
        let reg = Registry::new(vec![&CARD, &VER4_SRC, &DM4, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        let mut src = inst(1, &["T-V4"]);
        src.set_facedown_digivolution(vec!["T-UNDER".into(), "T-UNDER".into()]); // 2 face-down cards
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["EX9-063".into()];
        g.players[0].trash = vec!["T-DM4".into()];
        g.players[0].deck = vec!["T-UNDER".into(); 3];
        // The face-down cards make box[1] (`WhenDigivolvingOrAttacking`) payable, so it asks: decline
        // it, and this test isolates the cost reducer.
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(0),
                Answer::Bool(true),
                Answer::Indices(vec![]),
            ],
        );
        assert_eq!(
            e.committed().memory,
            10 - 2,
            "the source's 2 face-down cards reduced the digivolve cost by 2 (paid 4 − 2)"
        );
    }

    // Inherited ＜Alliance＞ is granted to the carrier below the top.
    #[test]
    fn inherited_grants_alliance() {
        let reg = Registry::new(vec![&CARD, &UNDER]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-063", "T-UNDER"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Alliance,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Alliance));
    }
}
