//! EX9-057 Abbadomon Core（アバドモンコア） — Black Digimon, Lv.7, DP 15000, play cost 15, Mega, Unidentified.
//! Digivolve: [Special Digivolution Condition] [Digivolve] [Abbadomon]: Cost 4.
//! Effect: {Breeding} [Opponent's Turn] When one of your opponent's Digimon attacks, by returning 4
//!         [Negamon] from your trash or your Digimon's digivolution cards to the bottom of the Digi-Egg
//!         deck, this Digimon moves to the battle area.
//!         ＜Collision＞ ＜Piercing＞ ＜Security A. +1＞ ＜Reboot＞ ＜Blocker＞
//!         [When Moving] [When Digivolving] [When Attacking] By placing 3 level 6 or lower Digimon cards
//!         with [Negamon] in their texts from your trash as this Digimon's top digivolution cards,
//!         delete all of your opponent's lowest level Digimon.

use crate::card_query::catalog::ex9_057 as query;
use crate::cards::prelude::*;

fn placeable_negamon_text(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 6)
        && crate::card_query::catalog::ex9_057::TEXT_NEGAMON.matches(&d)
}

use crate::decision::prompt::catalog::ex9_057::MOVE_GATE;
use crate::decision::prompt::catalog::ex9_057::PLACE_GATE;
use crate::decision::prompt::catalog::ex9_057::PLACE_PICK;

use crate::decision::prompt::catalog::ex9_057::MOVE_PICK;

static BREEDING_MOVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MOVE_GATE),
    payment: CostPlan::One(CostPart::ReturnDigiEggs {
        include_digivolution: true,
        accept: |d| query::PRINTED_1.matches(&d),
        count: 4,
        prompt: &MOVE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::MoveBreedingToBattle {
            player: p,
        }]))
    }),
});

const BATTLE_BOX_STAGES: EffectStage = EffectStage::If {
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
            accept: placeable_negamon_text,
            count: CostCardCount::Exact(3),
            auto_all: true,
            prompt: &PLACE_PICK,
            below_top: true,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let mut ops: Vec<Op> = Vec::new();
            // Delete ALL of the opponent's lowest-level Digimon.
            let opp = ctx.all_digimons(Filter::opponent_digimon());
            let lowest = CardNumber::lowest(opp.iter().map(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
            }));
            let ll = lowest;
            if ll.exists() {
                let mut batch_targets = Vec::new();
                for iid in &opp {
                    if top_card_def(ctx.game, ctx.registry, iid)
                        .map_or(CardNumber::ABSENT, |d| d.effective_level())
                        == ll
                    {
                        batch_targets.push(iid.clone());
                    }
                }
                ops.extend(
                    Simultaneous::Delete {
                        targets: batch_targets,
                    }
                    .into_ops(),
                );
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-057",
    name: "アバドモンコア",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    form: Form::Mega,
    colors: &[Color::Black],
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    // Printed "Black 5 from Lv.6" + the SDC "[Digivolve] [Abbadomon]: Cost 4".
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("アバドモン"),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    properties: &[
        Property::Collision,
        Property::Piercing,
        Property::SecurityAttack(1),
        Property::Reboot,
        Property::Blocker,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [When Digivolving] [When Attacking]",
                "【移動時】【進化時】【アタック時】",
                "【移動時】【進化時】【攻擊時】",
                "【移动时】【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Moving] [When Digivolving] [When Attacking] By placing 3 level 6 or lower Digimon cards with [Negamon] in their texts from your trash as this Digimon's top digivolution cards, delete all of your opponent's lowest level Digimon.",
                "【移動時】【進化時】【アタック時】自分のトラッシュから、「ネガーモン」の記述があるLv.6以下のデジモンカード3枚をこのデジモンの進化元の上に置くことで、最もLv.の低い相手のデジモン全てを消滅させる。",
                "【移動時】【進化時】【攻擊時】從我方廢卡區中，將3張有記載「負面獸」Lv.6以下的數碼寶貝卡放置在此數碼寶貝的進化元上面，並消滅對方全數Lv.最低的數碼寶貝。",
                "【移动时】【进化时】【攻击时】可从我方的废弃区中，将3张记述有“负面兽”且等级不高于Lv.6的数码宝贝卡牌置于此数码宝贝的进化源最上方，并消灭对方所有Lv.数值最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Breeding} [Opponent's Turn]",
                "{育成}【相手のターン】",
                "｛育成｝【對方回合】",
                "{养成}【对方的回合】",
            )),
            text: PromptText::new(
                "{Breeding} [Opponent's Turn] When one of your opponent's Digimon attacks, by returning 4 [Negamon] from your trash or your Digimon's digivolution cards to the bottom of the Digi-Egg deck, this Digimon moves to the battle area.＜Collision＞ ＜Piercing＞ ＜Security A. +1＞ ＜Reboot＞ ＜Blocker＞",
                "{育成}【相手のターン】相手のデジモンがアタックしたとき、自分のトラッシュかデジモンの進化元から、「ネガーモン」4枚をデジタマデッキの下に戻すことで、このデジモンをバトルエリアに移動させる。≪衝突≫≪貫通≫≪Sアタック+1≫≪再起動≫≪ブロッカー≫",
                "｛育成｝【對方回合】對方的數碼寶貝攻擊時，從我方廢卡區中或從數碼寶貝的進化元中，將4張「負面獸」放回數碼蛋卡組下面，並將此數碼寶貝移動到戰鬥區。《衝突》《貫通》《S攻擊+1》《再起動》《格擋》",
                "{养成}【对方的回合】当对方的数码宝贝进行攻击时，可从我方废弃区中或我方数码宝贝的进化源中，将4张“负面兽”放回到数码蛋卡组的最下方，并将此数码宝贝移动到战斗区。\n《冲突》《贯通》《安防攻击+1》《重启》《阻挡者》",
            ),
        },
    ],
    effects: &[
        // Printed `[Effect]` box: live only off the breeding stack's TOP card (§4-3-3).
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::BreedingTop,
                uses_per_turn: 0,
                condition: None,
                stages: &BREEDING_MOVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenMoving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &BATTLE_BOX_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &BATTLE_BOX_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &BATTLE_BOX_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ≤Lv.6 [Negamon]-text Digimon (EX9-054 is on the has_negamon_in_text allowlist).
    static NTEXT: CardDef = CardDef {
        number: "EX9-054",
        name: "レアレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_LO: CardDef = CardDef {
        number: "T-LO",
        name: "Lomon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HI: CardDef = CardDef {
        number: "T-HI",
        name: "Himon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// A black Lv.6 for the printed digivolve line. NOT named Abbadomon, so only ONE of the two
    /// cost lines matches and the engine does not ask a `ChooseMode` first.
    static SRC6: CardDef = CardDef {
        number: "T-S6",
        name: "Src6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    /// An Option in security: it checks without opening a §13-1-8-3 battle.
    static SEC_OPT: CardDef = CardDef {
        number: "T-SOPT",
        name: "Secopt",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &NTEXT, &OPP_LO, &OPP_HI, &SRC6, &SEC_OPT])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    /// A suspended opponent Digimon: §16-30 ＜Collision＞ makes EVERY unsuspended defender a legal
    /// ＜Blocker＞ and then forces a block, so the tests that measure the effect keep them suspended.
    fn suspended(iid: crate::Iid, cards: &[&str]) -> Instance {
        let mut i = inst(iid, cards);
        i.suspended = true;
        i
    }

    // [When Moving]: the §6-4 breeding→battle promotion fires the box — place 3 [Negamon]-text
    // trash Digimon, then delete the opponent's lowest-level Digimon.
    #[test]
    fn when_moving_places_three_and_deletes_lowest() {
        let reg = registry();
        let mut g = base_game();
        g.turn = 1; // p1 passing opens p0's turn, whose breeding phase offers the move
        g.memory = -3;
        g.players[0].breeding.push(inst(1, &["EX9-057"]));
        g.players[0].trash = vec!["EX9-054".into(); 4];
        g.players[0].deck = vec!["T-LO".into()]; // the new turn's draw
        g.players[1].battle.push(inst(10, &["T-LO"])); // Lv.3 = the lowest
        g.players[1].battle.push(inst(11, &["T-HI"])); // Lv.5
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Pass,
            &[
                Answer::Number(1), // breeding phase: options are ["nothing", "move"]
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1, 2])))), // 3 of the 4 eligible trash Digimon
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].breeding.is_empty(),
            "it left the breeding area"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("moved to the battle area");
        assert_eq!(
            me.stack(),
            vec![
                "EX9-054".to_string(),
                "EX9-054".to_string(),
                "EX9-054".to_string(),
                "EX9-057".to_string(),
            ],
            "the 3 placed cards sit directly under the top card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent's lowest-level Digimon was deleted"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    // [When Attacking]: place 3 [Negamon]-text trash Digimon, then delete ALL of the opponent's
    // lowest-level Digimon (both Lv.3s, not the Lv.5).
    #[test]
    fn when_attacking_places_three_and_deletes_every_lowest() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-057"]));
        g.players[0].trash = vec!["EX9-054".into(); 4];
        g.players[1].battle.push(suspended(10, &["T-LO"])); // Lv.3
        g.players[1].battle.push(suspended(11, &["T-HI"])); // Lv.5
        g.players[1].battle.push(suspended(12, &["T-LO"])); // Lv.3
        // ＜Security Attack +1＞ checks 2 cards; Options avoid a §13-1-8-3 battle.
        g.players[1].security = vec!["T-SOPT".into(), "T-SOPT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1, 2,
            ]))))],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![11],
            "every Lv.3 went; the Lv.5 stayed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .stack()
                .len(),
            4,
            "3 placed digivolution cards under the top"
        );
        assert_eq!(c.players[0].trash.len(), 1, "3 of the 4 were spent");
    }

    // [When Digivolving]: the same box off the printed Black-Lv.6 line.
    #[test]
    fn when_digivolving_places_three_and_deletes_lowest() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-S6"]));
        g.players[0].hand = vec!["EX9-057".into()];
        g.players[0].deck = vec!["T-LO".into()]; // §8-1-3 digivolve draw
        g.players[0].trash = vec!["EX9-054".into(); 4];
        g.players[1].battle.push(inst(10, &["T-LO"]));
        g.players[1].battle.push(inst(11, &["T-HI"]));
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1, 2,
            ]))))],
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still there");
        assert_eq!(me.stack_top().map(String::as_str), Some("EX9-057"));
        assert_eq!(me.stack().len(), 5, "T-S6 + 3 placed + EX9-057");
    }

    /// A [Negamon] for the {Breeding} return cost. Deliberately NOT on the `has_negamon_in_text`
    /// allowlist, so it can pay the return cost without also making the `[When Moving]` placement
    /// cost payable — the move test then measures exactly one box.
    static NEGA: CardDef = CardDef {
        number: "T-NEG",
        name: "ネガーモン",
        card_type: CardType::DigiEgg,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    static OTHER_EGG: CardDef = CardDef {
        number: "T-OTHER-EGG",
        name: "Other Egg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn breeding_registry() -> Registry {
        Registry::new(vec![
            &CARD, &NTEXT, &OPP_LO, &OPP_HI, &SRC6, &SEC_OPT, &NEGA, &OTHER_EGG,
        ])
    }

    // Returning the full cost allows movement before the attack's block window.
    #[test]
    fn opponent_attack_opens_the_breeding_window_and_moves_to_battle() {
        let reg = breeding_registry();
        let mut g = base_game();
        g.turn = 1; // the OPPONENT's turn — [Opponent's Turn] from p0's seat
        g.memory = -3; // p1 has the memory; a non-negative value would end the turn instead
        g.players[0].breeding.push(inst(1, &["EX9-057"]));
        g.players[0].trash = vec!["T-NEG".into(); 4];
        g.players[0].egg_deck = vec!["T-NEG".into()];
        g.players[0].security = vec!["T-SOPT".into(), "T-SOPT".into()]; // Options: no §13 battle
        g.players[1].battle.push(inst(10, &["T-HI"])); // the attacker
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0, 1, 2, 3]), // the {Breeding} activation gate
                Answer::Indices(vec![0, 1, 2, 3]),
                // It landed in the battle area WITH ＜Blocker＞, so the §11-4 block window now
                // offers it — decline (the move is what this test measures).
                Answer::Iids(vec![]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].breeding.is_empty(),
            "it left the breeding area"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "it moved to the battle area"
        );
        assert_eq!(
            c.players[0].egg_deck,
            vec![
                "T-NEG".to_string(),
                "T-NEG".to_string(),
                "T-NEG".to_string(),
                "T-NEG".to_string(),
                "T-NEG".to_string(),
            ],
            "the 4 [Negamon] went to the BOTTOM of the Digi-Egg deck (index 0 is the bottom)"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-NEG"),
            "the 4 [Negamon] left the trash (the checked security Option is what remains there)"
        );
    }

    #[test]
    fn three_trash_and_one_face_up_negamon_pay_before_the_block_window() {
        let reg = breeding_registry();
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[0].breeding.push(inst(1, &["EX9-057"]));
        g.players[0].trash = vec!["T-NEG".into(); 3];
        g.players[0].egg_deck = vec!["T-OTHER-EGG".into()];
        g.players[0].security = vec!["T-SOPT".into(); 2];
        // Slot zero is unrelated: the filtered candidate must still return slot one.
        g.players[0]
            .battle
            .push(inst(2, &["T-S6", "T-NEG", "T-HI"]));
        g.players[1].battle.push(inst(10, &["T-HI"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(
                &mut e,
                Action::Attack {
                    attacker: 10,
                    target: crate::AttackTargetData::Player
                }
            ),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision()
                .expect("return gate")
                .prompt
                .processing_label
                .as_ref(),
            Some(MOVE_GATE.text())
        );
        let pick = e.decision().expect("mixed source pick");
        assert_eq!(pick.prompt.label.as_ref(), Some(MOVE_PICK.text()));
        let DecisionKind::ChooseCards {
            options,
            zones,
            locations,
            min,
            max,
            ..
        } = pick.kind.selection_kind()
        else {
            panic!("expected mixed card pick");
        };
        assert_eq!(options, &vec!["T-NEG".to_string(); 4]);
        assert_eq!(
            zones,
            &vec![
                CardZone::Trash,
                CardZone::Trash,
                CardZone::Trash,
                CardZone::Under
            ]
        );
        assert_eq!(
            locations,
            &vec![
                None,
                None,
                None,
                Some(crate::PickLocationData {
                    iid: 2,
                    position: Some(1)
                })
            ]
        );
        assert_eq!((*min, *max), (4, 4));
        assert_eq!(
            crate::cards::common::resume_with_placement_order(
                &mut e,
                Answer::Indices(vec![0, 1, 2, 3])
            ),
            StepResult::AwaitDecision
        );
        let live = e.game();
        assert_eq!(
            live.players[0].egg_deck,
            vec!["T-NEG", "T-NEG", "T-NEG", "T-NEG", "T-OTHER-EGG"]
        );
        assert!(live.players[0].trash.is_empty());
        assert!(live.players[0].breeding.is_empty());
        assert_eq!(
            live.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("source host")
                .stack(),
            &["T-S6", "T-HI"]
        );
        let DecisionKind::ChooseDigimon { options, .. } =
            e.decision().expect("block window").kind.selection_kind()
        else {
            panic!("expected block pick");
        };
        assert!(options.contains(&1));
        assert_eq!(
            crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![])),
            StepResult::Idle
        );
    }

    // Face-down cards have no name and cannot contribute to a named return cost.
    #[test]
    fn three_trash_and_face_down_negamon_cannot_pay_the_return_cost() {
        assert_short_return_not_offered(true);
    }

    #[test]
    fn three_trash_negamon_cannot_pay_and_opponent_under_card_is_not_a_source() {
        assert_short_return_not_offered(false);
    }

    fn assert_short_return_not_offered(face_down: bool) {
        let reg = breeding_registry();
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[0].breeding.push(inst(1, &["EX9-057"]));
        g.players[0].trash = vec!["T-NEG".into(); 3]; // only 3 in the trash
        g.players[0].egg_deck = vec!["T-NEG".into()];
        g.players[0].security = vec!["T-SOPT".into(), "T-SOPT".into()];
        // Neither face-down cards nor the opponent's sources can pay this cost.
        let host = inst(2, &["T-HI"]);
        g.players[0].battle.push(if face_down {
            host.with_facedown_digivolution(vec!["T-NEG".into()])
        } else {
            host
        });
        g.players[1].battle.push(inst(10, &["T-NEG", "T-HI"]));
        let mut e = Engine::new(g, &reg);
        // An empty script: a gate would be a pause, and `act_scripted` panics on one.
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].breeding.len(),
            1,
            "3 trash [Negamon] + a face-down digivolution card is not 4: the window never opened"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-NEG").count(),
            3,
            "no cost was paid (the checked security Option is the only other trash card)"
        );
        assert_eq!(
            c.players[0].egg_deck.len(),
            1,
            "nothing went to the Digi-Egg deck"
        );
    }

    // Direction: "when one of your OPPONENT's Digimon attacks" — your own attack must not open the
    // window. `act_scripted` with an empty script panics if any pause is raised.
    #[test]
    fn your_own_attack_does_not_open_the_breeding_window() {
        let reg = breeding_registry();
        let mut g = base_game();
        g.players[0].breeding.push(inst(1, &["EX9-057"]));
        g.players[0].trash = vec!["T-NEG".into(); 4];
        g.players[0].egg_deck = vec!["T-NEG".into()];
        g.players[0].battle.push(inst(2, &["T-HI"])); // p0's own attacker
        g.players[1].battle.push(suspended(10, &["T-LO"]));
        g.players[1].security = vec!["T-SOPT".into(), "T-SOPT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "it never moved to the battle area"
        );
        assert_eq!(
            c.players[0].breeding.len(),
            1,
            "your own attack is not [Opponent's Turn] — it stays in the breeding area"
        );
        assert_eq!(c.players[0].trash.len(), 4, "no cost was paid");
    }

    // Fewer than 3 eligible trash Digimon = an unpayable placement cost: no gate, no deletion.
    #[test]
    fn fewer_than_three_placeable_skips_the_box() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-057"]));
        g.players[0].trash = vec!["EX9-054".into(); 2];
        g.players[1].battle.push(suspended(10, &["T-LO"]));
        g.players[1].security = vec!["T-SOPT".into(), "T-SOPT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "nothing was deleted"
        );
    }
}
