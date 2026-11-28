//! BT23-045 TigerVespamon ACE（タイガーヴェスパモンACE） — Digimon / Green·Black / Lv.6 / DP 12000 / play 8 / Mega / Virus /
//!   [Cyborg]·[X Antibody]·[Royal Base]·[Zaxon]·[CS].
//! Digivolve: Green·Black Lv.5: Cost 4. [Special Digivolution Condition] [Digivolve] Lv.5
//!   w/[Royal Base]/[CS] trait: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying
//!     the cost.)
//!   [On Play] [When Digivolving] By placing 1 [Royal Base] or [Zaxon] trait Digimon card from your
//!     hand or trash face up as the bottom security card, return 1 of your opponent's Digimon with
//!     as much or less DP as this Digimon to the hand.
//!   [All Turns] When this Digimon suspends, by flipping your top face-up security card face down,
//!     1 of your Digimon unsuspends.
//!   (Rule) Trait: Has [Insectoid] Type.
//! [Special Rule] ＜Overflow (-4)＞.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q5307/Q5308/Q5309/Q5310 — face-up security cards stay revealed, check normally, their
//!   [Security] effects trigger, and a security shuffle first turns them face down.
//!
//! References: §15-7, §2-3-1-4, §4-19, §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_045::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt23_045::FLIP_GATE;
use crate::decision::prompt::catalog::bt23_045::PLACE_GATE;
use crate::decision::prompt::catalog::bt23_045::PLACE_PICK;
use crate::decision::prompt::catalog::bt23_045::UNSUSPEND_PICK;

/// "1 [Royal Base] or [Zaxon] trait Digimon card" — the placement-cost candidate.
fn royal_base_or_zaxon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt23_045::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt23_045::TRAIT_EXACT_2.matches(&d))
}

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT23-045");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: "By placing 1 [Royal Base]/[Zaxon] trait Digimon card from your
/// hand or trash face up as the bottom security card, return 1 of your opponent's Digimon with as
/// much or less DP as this Digimon to the hand."
static PLACE_COST_THEN_BOUNCE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardOnSecurity {
            sources: CostCardSources::HandOrTrash,
            accept: royal_base_or_zaxon_digimon,
            prompt: &PLACE_PICK,
            top: false,
            face_up: true,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            // "return 1 of your opponent's Digimon with as much or less DP as this Digimon to the
            // hand" — the comparison reads this Digimon's EFFECTIVE DP at resolution.
            let self_dp = ctx.game.dp(ctx.registry, &me);
            let Some(target) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_dp(self_dp),
                false,
                &BOUNCE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
        }),
    }),
};

/// `[All Turns]` "When this Digimon suspends, by flipping your top face-up security card face down,
/// 1 of your Digimon unsuspends."
static WHEN_SUSPENDED_FLIP_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members
            .iter()
            .any(|member| Some(member.iid.clone()) == ctx.self_iid.clone())
        {
            return false; // "when THIS Digimon suspends" (broadcast event)
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&FLIP_GATE),
        payment: CostPlan::One(CostPart::FlipOwnSecurityFaceDown),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: target }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-045",
    name: "タイガーヴェスパモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // Printed "Green·Black Lv.5 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Royal Base]/[CS] trait: Cost 3 (trait-OR → two lines).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
        crate::TypeTrait::ZAXON,
        crate::TypeTrait::CS,
    ],
    // (Rule) Trait: Has [Insectoid] Type.
    rule_traits: &["昆虫型"],
    // §2-3-1-4: "ACE" is a name suffix, not part of the name.
    also_named: &["タイガーヴェスパモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "{手牌}【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "{手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 [Royal Base] or [Zaxon] trait Digimon card from your hand or trash face up as the bottom security card, return 1 of your opponent's Digimon with as much or less DP as this Digimon to the hand.",
                "【登場時】【進化時】自分の手札/トラッシュから、特徴に「ローヤルベース」/「ザクソン」を持つデジモンカード1枚をセキュリティの下に表向きで置くことで、このデジモンのDP以下の相手のデジモン1体を手札に戻す。",
                "【登場時】【進化時】從我方手牌/廢卡區中，將1張擁有「皇家基地」/「ZAXON」特徵的數碼寶貝卡正面朝上放置在安全區下面，並將對方1隻DP值低於等於此數碼寶貝的數碼寶貝放回手牌。",
                "【登场时】【进化时】可从我方的手牌/废弃区中，将1张拥有“皇家基地”/“Zaxon”特征的数码宝贝卡牌正面朝上置于安防区最下方，并将对方1只DP不高于此数码宝贝DP的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon suspends, by flipping your top face-up security card face down, 1 of your Digimon unsuspends.",
                "【お互いのターン】このデジモンがレストしたとき、自分の表向きのセキュリティを上から1枚裏向きにすることで、自分のデジモン1体をアクティブにする。",
                "【雙方回合】此數碼寶貝休息時，從我方安全區上面將1張正面朝上的卡片翻成背面朝上，將我方1隻數碼寶貝置為活動狀態。",
                "【双方的回合】当此数码宝贝转换为休息状态时，可将我方安防区最上方1张正面朝上的卡牌变为正面朝下，并将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_COST_THEN_BOUNCE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_COST_THEN_BOUNCE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_SUSPENDED_FLIP_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RB_CARD: CardDef = CardDef {
        number: "T-RB",
        name: "Royalmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An over-DP opponent (13000 > 12000): must NOT be a bounce candidate.
    static BIGFOE: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // A Main-phase helper that suspends iid 1 by effect.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: the defender's sole hand-counter option auto-activates
    // at counter timing — the field source blast-digivolves into TigerVespamon ACE for free.
    #[test]
    fn hand_counter_blast_digivolves_for_free() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        static ATTACKER: CardDef = CardDef {
            number: "T-ATTK",
            name: "Attackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &ATTACKER, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // the attacker's turn — p0 defends
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false)); // the digivolve source
        g.players[0].hand = vec!["BT23-045".into()];
        g.players[0].security = vec![SecCard::down("T-FOE".into())];
        g.players[1].battle.push(inst(10, &["T-ATTK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT23-045"),
            "the source blast-digivolved into TigerVespamon ACE"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            -3,
            "no cost paid — the digivolution was free (Counter ＜Blast Digivolve＞)"
        );
    }

    // [On Play]: pay the cost from HAND (face-up bottom security) → bounce an opponent ≤12000 DP.
    #[test]
    fn on_play_places_face_up_bottom_security_and_bounces() {
        let reg = Registry::new(vec![&CARD, &RB_CARD, &FOE, &BIGFOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-045".into(), "T-RB".into()];
        g.players[0].security = vec![SecCard::down("T-FOE".into())];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10),
                        "the 7000-DP Digimon is a bounce candidate"
                    );
                    assert!(
                        !options.contains(&11),
                        "the 13000-DP Digimon exceeds this Digimon's DP"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The cost card is the BOTTOM security card (index 0), FACE UP.
        assert_eq!(
            c.players[0].security.len(),
            2,
            "one card was added to security"
        );
        let bottom = c.players[0].security.first().expect("bottom");
        assert_eq!(
            bottom.card, "T-RB",
            "the [Royal Base] card is the bottom security card"
        );
        assert!(bottom.faceup, "placed face up (Q5307)");
        // The opponent Digimon was returned to the hand.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the bounced Digimon left the field"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FOE".to_string()),
            "…and reached the hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the over-DP Digimon stays"
        );
    }

    // [When Digivolving]: the identical place-cost-then-bounce body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_places_face_up_bottom_security_and_bounces() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &RB_CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["BT23-045".into(), "T-RB".into()];
        g.players[0].deck = vec!["T-RB".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let bottom = c.players[0].security.first().expect("bottom");
        assert_eq!(bottom.card, "T-RB");
        assert!(bottom.faceup);
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the bounced Digimon left the field"
        );
    }

    // [All Turns]: an effect suspends this Digimon → flip the top FACE-UP security card face down,
    // 1 of your Digimon unsuspends.
    #[test]
    fn when_suspended_flips_security_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-045"], false));
        g.players[0].battle.push(inst(2, &["T-FOE"], true)); // an already-suspended ally
        g.players[0].battle.push(inst(9, &["T-SUS"], false));
        g.players[0].security = vec![
            SecCard::down("T-FOE".into()),
            SecCard::up("T-FOE".into()), // top (tail) — face up
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].security.iter().all(|s| !s.faceup),
            "the top face-up security card was flipped face down (N1)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the chosen ally unsuspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "this Digimon itself stays suspended"
        );
    }

    // With NO face-up security card the cost is unpayable — no decision, nothing happens.
    #[test]
    fn when_suspended_unpayable_without_face_up_security() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-045"], false));
        g.players[0].battle.push(inst(2, &["T-FOE"], true));
        g.players[0].battle.push(inst(9, &["T-SUS"], false));
        g.players[0].security = vec![SecCard::down("T-FOE".into())]; // all face down
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "no face-up security → the cost is unpayable → the ally stays suspended"
        );
    }

    // Q5331: the real 045 body is invoked by a synthetic field Main, so this
    // isolates the public-trash source rule without claiming a whole true-card game.
    #[test]
    fn invoked_cost_can_decline_or_use_either_source_after_restore() {
        static INVOKER: CardDef = CardDef {
            number: "T-045-INVOKER",
            name: "Invoker",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ActivateSecurityEffectBox {
                                player: ctx.controller,
                                sec_index: 0,
                                when: When::OnPlay,
                                invocation: crate::EffectInvocationData {
                                    as_this_effect: ctx.self_iid.clone(),

                                    all_boxes: false,
                                    under_card: None,
                                    optional: false,
                                },
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RB_CARD, &INVOKER]);
        for has_trash in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 2;
            game.memory = 5;
            game.next_iid = 10;
            game.players[0]
                .battle
                .push(inst(1, &[INVOKER.number], false));
            game.players[0]
                .security
                .push(SecCard::up(CARD.number.into()));
            game.players[0].hand.push(RB_CARD.number.into());
            if has_trash {
                game.players[0].trash.push(RB_CARD.number.into());
            }
            let mut engine = Engine::new(game, &reg);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            let prompt = &engine.decision().unwrap().prompt;
            assert_eq!(prompt.source.as_deref(), Some(INVOKER.number));
            assert_eq!(prompt.source_iid, Some(1));
            assert_eq!(prompt.invoked_from.as_deref(), Some(CARD.number));
            assert_eq!(prompt.inherited_from, None);
            assert!(!prompt.link);
            assert_eq!(prompt.timing, Some(EffectTiming::OnPlay));
            let wire = serde_json::to_value(prompt).unwrap();
            assert_eq!(wire["invoked_from"], CARD.number);
            assert!(wire.get("inherited_from").is_none());
            assert!(matches!(
                engine.decision().unwrap().kind,
                DecisionKind::Optional { .. }
            ));
            let saved = serde_json::to_string(&engine.snapshot()).unwrap();
            let mut declined = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
            assert_eq!(
                declined.answer_choice(Answer::Bool(false)),
                StepResult::Idle
            );
            assert_eq!(declined.committed().players[0].hand.len(), 1);
            assert_eq!(
                declined.committed().players[0].trash.len(),
                usize::from(has_trash)
            );
            assert_eq!(declined.committed().players[0].security.len(), 1);
            for pick in 0..=usize::from(has_trash) {
                let mut accepted = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
                assert!(matches!(
                    accepted.decision().unwrap().kind.selection_kind(),
                    DecisionKind::ChooseCards { .. }
                ));
                let mut restored = Engine::restore(accepted.snapshot(), &reg);
                for e in [&mut accepted, &mut restored] {
                    assert_eq!(
                        e.answer_choice(Answer::Indices(vec![pick])),
                        StepResult::Idle
                    );
                    assert!(e.events().iter().any(|event| matches!(event,
                        ClientEvent::EffectActivated { source, invoked_from: Some(donor), inherited_from: None, granted: false, link: false, .. }
                        if source.card.as_deref() == Some(INVOKER.number)
                            && donor.card.as_deref() == Some(CARD.number))));
                    assert_eq!(e.committed().players[0].hand.len(), usize::from(pick == 1));
                    assert_eq!(
                        e.committed().players[0].trash.len(),
                        usize::from(has_trash && pick == 0)
                    );
                    assert_eq!(e.committed().players[0].security.len(), 2);
                    assert_eq!(e.committed().players[0].security[0].card, RB_CARD.number);
                }
                assert_eq!(
                    serde_json::to_value(accepted.committed()).unwrap(),
                    serde_json::to_value(restored.committed()).unwrap()
                );
            }
        }
    }
    use crate::state_selection_test_support::{input as state_input, instance as state_instance};

    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_actual_security_flip_can_choose_active_ally()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (rested, pay, faceup) in [
            (false, true, true),
            (true, true, true),
            (true, false, true),
            (true, true, false),
        ] {
            // Trusted snapshot: TigerVespamon ACE is an old attacker; one public security card funds its cost.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![
                state_instance(1, &[CARD.number], false),
                state_instance(2, &["ST1-03"], rested),
                state_instance(3, &["ST1-03"], true),
            ];
            game.players[0].security = vec![SecCard {
                card: "ST1-03".into(),
                faceup,
            }];
            game.players[1].security = vec!["ST1-03".into(); 2];
            let mut engine = Engine::new(game, &registry);
            let mut step = state_input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            let mut saw_cost = false;
            let mut saw_benefit = false;
            for _ in 0..20 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine.decision().ok_or("security flip decision")?;
                let answer = match d.kind.selection_kind() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        saw_cost = true;
                        Answer::Bool(pay)
                    }
                    DecisionKind::ChooseDigimon {
                        options, min, max, ..
                    } => {
                        saw_benefit = true;
                        assert_eq!(options, &vec![1, 2, 3]);
                        assert_eq!((*min, *max), (1, 1));
                        Answer::Iids(vec![2])
                    }
                    _ => return Err("unexpected security flip question".into()),
                };
                step = state_selection_answer(&mut engine, &registry, answer)?;
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(saw_cost, faceup);
            assert_eq!(saw_benefit, faceup && pay);
            assert_eq!(
                engine.committed().players[0]
                    .security
                    .first()
                    .map(|c| c.faceup),
                Some(faceup && !pay)
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .map(|i| i.suspended),
                Some(rested && !(faceup && pay))
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .map(|i| i.suspended),
                Some(true)
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .map(|i| i.suspended),
                Some(true)
            );
        }
        Ok(())
    }
}
