//! BT21-083 Taiki Kudo（工藤タイキ） — Tamer / Red·Yellow / play cost 4 / [General]·[Xros Heart]·[Hero].
//! [Effect]
//!   [Start of Your Main Phase] By placing 1 Digimon card with the [Xros Heart], [Blue Flare] or [Hero]
//!     trait from your hand under this Tamer, ＜Draw 1＞ and gain 1 memory.
//!   [Your Turn] When your Digimon are played or digivolve, if any of them have the [Xros Heart] or
//!     [Hero] trait, by suspending this Tamer, one of them may attack.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q4597 — a card placed under this Tamer goes to the BOTTOM of the cards under it. Q4598 — with
//!   two copies, only the first's attack resolves (a new attack can't be declared during an attack).
//!
//! References: §15-7, §15-7-5.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt21_083::PLAYED_ATTACK_PICK;

use crate::decision::prompt::catalog::bt21_083::ATTACK_GATE;
use crate::decision::prompt::catalog::bt21_083::PLACE_GATE;
use crate::decision::prompt::catalog::bt21_083::PLACE_PICK;

fn xros_or_hero(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt21_083::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt21_083::TRAIT_EXACT_2.matches(&d)
}

fn place_candidate(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_083::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_083::TRAIT_EXACT_3.matches(&d)
            || crate::card_query::catalog::bt21_083::TRAIT_EXACT_2.matches(&d))
}

static START_MAIN_PLACE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
            accept: Some(place_candidate),
            card_prompt: &PLACE_PICK,
            host: CostPlacementHost::This,
            cards: CostTamerCards::FaceUp(CostCardSources::Hand),
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![
                Op::Draw { player: p, n: 1 },
                Op::GainMemory {
                    player: p,
                    delta: 1,
                },
            ]))
        }),
    }),
};

static ON_PLAYED_OR_DIGIVOLVE_CAPTURE: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return Ok(None); // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(None);
        };
        // The triggering Digimon (own side).
        let subjects: Vec<Iid> = your_played_or_digivolved(ctx)
            .into_iter()
            .filter(|iid| {
                top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| xros_or_hero(&d))
            })
            .collect();
        if subjects.is_empty() {
            return Ok(None);
        }
        // §15-7-4 "by suspending this Tamer" (optional; fail-closed when suspended / restricted).
        // §15-7-5: whether that Digimon can legally attack is the benefit's business — `Op::ForceAttack`
        // no-ops on a Digimon that cannot, and the cost is paid either way.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return Ok(None);
        }

        Ok(Some(subjects))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ATTACK_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, input| {
            // The captured subject can disappear while the suspension cost resolves.
            let subjects = input
                .captured()
                .iter()
                .filter(|iid| ctx.game.instance(iid).is_some())
                .cloned()
                .collect();
            let Some(trig) = ctx
                .pick_from_iids_prompt(subjects, 0, 1, &PLAYED_ATTACK_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ForceAttack {
                attacker: trig,
                end_of_turn: false,
                suspend: true,
                digimon_only: false,
            }]))
        }),
    }),
);

pub static CARD: CardDef = CardDef {
    number: "BT21-083",
    name: "工藤タイキ",
    card_type: CardType::Tamer,
    colors: &[Color::Red, Color::Yellow],
    play_cost: CardNumber::new(4),
    traits: &[
        crate::TypeTrait::GENERAL,
        crate::TypeTrait::XROS_HEART,
        crate::TypeTrait::HERO,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By placing 1 Digimon card with the [Xros Heart], [Blue Flare] or [Hero] trait from your hand under this Tamer, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴に「クロスハート」/「ブルーフレア」/「ヒーロー」を持つデジモンカード1枚をこのテイマーの下に置くことで、≪1ドロー≫し、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，將1張擁有「Xros Heart」/「Blue Flare」/「英雄」特徵的數碼寶貝卡放置在此馴獸師下面，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，将1张拥有“Xros Heart”/“蓝色闪耀”/“HERO”特征的数码宝贝卡牌置于此驯兽师的下方，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your Digimon are played or digivolve, if any of them have the [Xros Heart] or [Hero] trait, by suspending this Tamer, one of them may attack.",
                "【自分のターン】自分のデジモンが登場/進化したとき、そのデジモンが特徴に「クロスハート」/「ヒーロー」を持つなら、このテイマーをレストさせることで、そのデジモンでアタックできる。",
                "【我方回合】我方數碼寶貝登場/進化時，若該數碼寶貝擁有「Xros Heart」/「英雄」特徵，使此馴獸師休息，可以使用該數碼寶貝進行攻擊。",
                "【我方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝拥有“Xros Heart”/“HERO”特征，则可将此驯兽师转换为休息状态，并可以用该数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_MAIN_PLACE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenPlayedOrYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAYED_OR_DIGIVOLVE_CAPTURE.stage(),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XROS: CardDef = CardDef {
        number: "T-XR",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::XROS_HEART],
        // ＜Rush＞ so the just-played Digimon can attack the turn it enters (else summoning sickness
        // would make the "may attack" clause offer nothing).
        properties: &[Property::Rush],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase]: place an [Xros Heart] Digimon under the Tamer → draw 1 + gain memory.
    #[test]
    fn start_main_places_and_draws() {
        let reg = Registry::new(vec![&CARD, &XROS, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-083"], false));
        g.players[0].hand = vec!["T-XR".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-XR".to_string(), "BT21-083".to_string()],
            "Shoutmon placed under (bottom)"
        );
        assert_eq!(c.memory - mem_before, 1, "+1 memory");
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-XR"),
            "the Digimon left the hand"
        );
    }

    // [Your Turn]: playing an [Xros Heart] Digimon → suspend Tamer, that Digimon attacks.
    #[test]
    fn xros_play_lets_it_attack() {
        let reg = Registry::new(vec![&CARD, &XROS, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-083"], false));
        g.players[0].hand = vec!["T-XR".into()];
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut asked = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                asked = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    asked = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(asked, "the suspend-to-attack gate was offered");
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
    }

    // §15-7-5: a summoning-sick Digimon can't attack, but the suspend gate is still offered and
    // saying yes really suspends the Tamer.
    #[test]
    fn the_attack_gate_is_offered_when_the_digimon_cannot_attack() {
        // Same as XROS but WITHOUT ＜Rush＞ — it cannot attack the turn it enters (§11-2).
        static SICK_XROS: CardDef = CardDef {
            number: "T-SXR",
            name: "Sickmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SICK_XROS, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-083"], false));
        g.players[0].hand = vec!["T-SXR".into()];
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&ATTACK_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&ATTACK_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the suspend gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the summoning-sick Digimon never attacked"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Security]: play the Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec!["BT21-083".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-083")),
            "Taiki played from security for free"
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &XROS, &PLAIN]);
            let mut g = crate::cards::common::choice_obligation_game(8, 30);
            g.players[0].battle.push(inst(1, &["BT21-083"], false));
            g.players[0].hand = vec!["T-XR".into()];
            g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                },
            );
            let pending = crate::cards::common::choice_obligation_until(
                &mut e,
                first,
                PLAYED_ATTACK_PICK.text(),
            );
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(
                c.players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .expect("Tamer")
                    .suspended
            );
            assert_eq!(c.players[1 - seat].security.len(), 1);
            assert!(
                !c.players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 30)
                    .expect("played Digimon")
                    .suspended
            );
        }
    }
}
