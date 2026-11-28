//! BT23-086 Yuugo（ユーゴ） — Tamer / Black+Red / play cost 5 / [Zaxon]/[CS].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [On Play] By adding your top security card to the hand, you may place 1 Digimon card with
//!     the [Zaxon] trait from your hand or trash face up as the bottom security card.
//!   [End of Your Turn] By suspending this Tamer, 1 of your level 6 Digimon with the [Machine] or
//!     [Zaxon] trait may attack a player.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q5358/Q5359 — a face-up security card stays revealed and otherwise follows the standard
//!   security rules; Q5360 — its [Security] effect still triggers on a check; Q5361 — shuffling
//!   the stack turns every face-up card face down first.
//!
//! References: §11-2, §15-7, §15-7-5, §16-16.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_086::ATTACK_GATE;
use crate::decision::prompt::catalog::bt23_086::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt23_086::COST_GATE;
use crate::decision::prompt::catalog::bt23_086::PLACE_PICK;

/// "1 Digimon card with the [Zaxon] trait" — the security-placement target.
fn zaxon_digimon_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt23_086::TRAIT_EXACT_1.matches(&d)
}

/// `[Start of Your Turn]`: if you have 2 or less memory, set it to 3.
fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// `[On Play]`: by adding your top security card to the hand, you may place 1 [Zaxon] Digimon
/// card from your hand or trash face up as the BOTTOM security card.
/// The benefit half: place 1 [Zaxon] Digimon card from the hand or trash face up as the BOTTOM
/// security card, off the hand the paid cost produced (§15-1-6).
fn place_zaxon_from_hand_or_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let is_zaxon = |c: &str| ctx.registry.get(c).is_some_and(zaxon_digimon_card);
    // Combined candidates: (from_trash, index-in-zone, card).
    let mut cands: Vec<(bool, usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| is_zaxon(c))
        .map(|(i, c)| (false, i, c.clone()))
        .collect();
    cands.extend(
        ctx.game
            .trash(p)
            .iter()
            .enumerate()
            .filter(|(_, c)| is_zaxon(c))
            .map(|(i, c)| (true, i, c.clone())),
    );
    // "you may place" — the payoff stays optional after the cost (BT23-087 shape).
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
    // Zone tags only when the pick truly mixes zones (the common.rs convention).
    let mixed = cands.iter().any(|(t, _, _)| *t) && cands.iter().any(|(t, _, _)| !*t);
    let zones: Vec<CardZone> = if mixed {
        cands
            .iter()
            .map(|(t, _, _)| if *t { CardZone::Trash } else { CardZone::Hand })
            .collect()
    } else {
        Vec::new()
    };
    let Some(&pos) = ctx
        .pick_from_cards_zoned_prompt(opts, zones, 0, 1, &PLACE_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(match cands.get(pos) {
        Some(&(false, index, _)) => {
            Outcome::Sequence(vec![Op::PlaceHandCardOnSecurityTopFacedown {
                player: p,
                index,
                bottom: true,
                face_up: true,
            }])
        }
        Some(&(true, index, _)) => Outcome::Sequence(vec![Op::ToSecurityFromTrash {
            player: p,
            index,
            top: false,
            face_up: true,
        }]),
        None => Outcome::Nothing,
    })
}

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::AddOwnSecurityTopToHand),
    benefit: &EffectStage::Process(|ctx, _| place_zaxon_from_hand_or_trash(ctx)),
});

/// The controller's level-6 [Machine]/[Zaxon] Digimon that can plausibly attack (a pre-filter —
/// the op executor re-validates full §11-2 legality either way).
fn level6_attackers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            let ok_def = top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_digimon()
                    && d.is_level(6)
                    && (crate::card_query::catalog::bt23_086::TRAIT_EXACT_2.matches(&d)
                        || crate::card_query::catalog::bt23_086::TRAIT_EXACT_1.matches(&d))
            });
            ok_def
                && !inst.suspended()
                && (!inst.played_this_turn() || ctx.has_keyword(&inst.iid(), Property::Rush))
                && !ctx.restricted(&inst.iid(), Restriction::Attack)
                && !ctx.restricted(&inst.iid(), Restriction::AttackPlayers)
                && !ctx.restricted(&inst.iid(), Restriction::Suspend)
        })
        .map(|inst| inst.iid())
        .collect()
}

/// `[End of Your Turn]`: by suspending this Tamer, 1 of your level-6 [Machine]/[Zaxon] Digimon
/// may attack a player.
const END_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: only the cost's own payability decides whether to offer (the Tamer can suspend).
        // §15-7-5: whether an attack-capable level-6 exists is read in the continuation.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ATTACK_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the attacker pool is read, and chosen from, on the post-cost board.
            let cands = level6_attackers(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(attacker) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &ATTACKER_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
                attacker,
                scope: OptionalAttackScope::Player,
                end_of_turn: true,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-086",
    name: "ユーゴ",
    card_type: CardType::Tamer,
    colors: &[Color::Black, Color::Red],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::ZAXON, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By adding your top security card to the hand, you may place 1 Digimon card with the [Zaxon] trait from your hand or trash face up as the bottom security card.",
                "【登場時】自分のセキュリティを上から1枚手札に加えることで、自分の手札/トラッシュから、特徴に「ザクソン」を持つデジモンカード1枚をセキュリティの下に表向きで置ける。",
                "【登場時】從我方安全區最上面將1張卡片加入手牌，從我方手牌/廢卡區中，可將1張擁有「ZAXON」特徵的數碼寶貝卡正面朝上放置在安全區下面。",
                "【登场时】可将我方安防区最上方的1张卡牌加入手牌，并可以从我方的手牌/废弃区中，将1张拥有“Zaxon”特征的数码宝贝卡牌正面朝上置于安防区最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By suspending this Tamer, 1 of your level 6 Digimon with the [Machine] or [Zaxon] trait may attack a player.",
                "【自分のターン終了時】このテイマーをレストさせることで、特徴に「マシーン型」/「ザクソン」を持つLv.6の自分のデジモン1体でプレイヤーにアタックできる。",
                "【我方回合結束時】使此馴獸師休息，並可以使用我方1隻擁有「機械型」/「ZAXON」特徵Lv.6的數碼寶貝攻擊玩家。",
                "【我方的回合结束时】可将此驯兽师转换为休息状态，并可以用我方1只拥有“机械型”/“Zaxon”特征的Lv.6数码宝贝攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_STAGES,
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

    static ZAX: CardDef = CardDef {
        number: "T-ZAX",
        name: "Zaxmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ZAXON],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MACH6: CardDef = CardDef {
        number: "T-MACH6",
        name: "Mach6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g
    }

    fn drive(e: &mut Engine, first: Action) {
        let mut r = e.act(first);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
    }

    // [On Play]: pay the cost (top security → hand), place the trash [Zaxon] FACE UP at the
    // security BOTTOM (index 0).
    #[test]
    fn on_play_places_trash_zaxon_face_up_at_bottom() {
        let reg = Registry::new(vec![&CARD, &ZAX, &PLAIN, &FILLER]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT23-086".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-PLAIN".into()),
        ];
        g.players[0].trash = vec!["T-ZAX".into()];
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PLAIN"),
            "the top security card was added to the hand (cost)"
        );
        assert_eq!(c.players[0].security.len(), 2);
        let bottom = &c.players[0].security[0];
        assert_eq!(
            bottom.card, "T-ZAX",
            "the [Zaxon] landed at the security BOTTOM"
        );
        assert!(bottom.faceup, "…FACE UP");
        assert!(
            !c.players[0].security[1].faceup,
            "the untouched card stays face down"
        );
        assert!(c.players[0].trash.is_empty(), "the [Zaxon] left the trash");
    }

    // [On Play]: the just-added security top is ITSELF a [Zaxon] — it can be placed right back
    // (a hand source, read after the add).
    #[test]
    fn on_play_can_place_the_just_added_security_card() {
        let reg = Registry::new(vec![&CARD, &ZAX, &FILLER]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT23-086".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-ZAX".into()),
        ];
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 2);
        let bottom = &c.players[0].security[0];
        assert_eq!(
            bottom.card, "T-ZAX",
            "the just-added top was placed back at the bottom"
        );
        assert!(bottom.faceup, "…FACE UP");
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-ZAX"),
            "…and left the hand again"
        );
    }

    // §15-7-5: the cost may be paid even when the benefit cannot resolve — and the card the cost
    // adds is a face-down security card, which neither player may look at first (§3-1-2-2-1). So
    // "no [Zaxon] in hand or trash" does NOT withhold the offer; declining leaves the stack alone.
    #[test]
    fn no_zaxon_in_hand_or_trash_still_offers_the_cost() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &FILLER]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT23-086".into()];
        g.players[0].security = vec![SecCard::down("T-PLAIN".into())];
        g.players[0].trash = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the cost is payable, so it is offered (§15-7-5)"
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "declined → the security stack is untouched"
        );
    }

    // The face-down security top is never read to build the place list: with no [Zaxon] in hand
    // or trash, paying the cost adds the (non-[Zaxon]) top and the place clause finds nothing —
    // no second question, and the added card is in the hand.
    #[test]
    fn the_place_list_reads_the_hand_the_cost_produced() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &FILLER]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT23-086".into()];
        g.players[0].security = vec![SecCard::down("T-PLAIN".into())];
        g.players[0].trash = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::Idle,
            "the cost resolves and the place clause has no candidate — no further question"
        );
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the top security card left for the hand"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-PLAIN"),
            "and landed in the hand"
        );
    }

    // [End of Your Turn]: suspend Yuugo → the level-6 [Machine] attacks the player (the §16-16
    // turn-end gate is waived), eating p1's security card.
    #[test]
    fn end_of_turn_level6_attacks_player() {
        let reg = Registry::new(vec![&CARD, &MACH6, &PLAIN, &FILLER]);
        let mut g = main_game();
        g.memory = 2;
        g.turn_count = 6;
        g.players[0].battle.push(inst(1, &["BT23-086"]));
        g.players[0].battle.push(inst(2, &["T-MACH6"]));
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::AdvancePhase);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Yuugo suspended as the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the attacker suspended to attack"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the player attack checked the security"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-PLAIN"),
            "the losing security Digimon card was trashed"
        );
    }

    // §15-7-4/-5: no level-6 [Machine]/[Zaxon] → the gate is still offered; answering yes pays
    // the suspend and the attack clause is simply skipped.
    #[test]
    fn the_attack_gate_is_offered_with_no_level6() {
        let reg = Registry::new(vec![&CARD, &ZAX, &FILLER]);
        let mut g = main_game();
        g.memory = 2;
        g.players[0].battle.push(inst(1, &["BT23-086"]));
        g.players[0].battle.push(inst(2, &["T-ZAX"])); // level 4 — not a candidate
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with no level-6 attacker");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid — Yuugo suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the level-4 never attacked"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Start of Your Turn]: memory 2 or less → set to 3; above 2 → no-op (raw-Ctx read).
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.memory = 1;
        g.players[0].battle.push(inst(1, &["BT23-086"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT23-086".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Unsuspend),
            When::StartOf(Phase::Unsuspend),
            None,
            None,
            None,
            &[],
            0,
        );
        match start_of_turn(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                matches!(
                    ops.as_slice(),
                    [crate::OpData::SetMemory {
                        player: 0,
                        value: 3
                    }]
                ),
                "sets memory to 3, got {ops:?}"
            ),
            _ => panic!("expected a set-memory op"),
        }
        g.memory = 3;
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT23-086".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Unsuspend),
            When::StartOf(Phase::Unsuspend),
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(matches!(
            start_of_turn(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // Box coverage: the pure test above never applies its op through the engine, so it
    // leaves no trace attribution — drive the box end-to-end via Action::AdvancePhase too.
    #[test]
    fn start_of_turn_sets_memory_to_three_full_engine() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-086"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3 (was ≤ 2)");
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &MACH6]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-MACH6"]));
        g.players[0].security = vec!["BT23-086".into()];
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
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-086")),
            "Yuugo played from security for free"
        );
    }

    // §15-1-6 / §3-1-2-2-1 (A−): the place list is read off the hand the paid cost PRODUCED — a
    // [Zaxon] Digimon face down in security is not a candidate before it moves.
    #[test]
    fn the_place_list_never_reads_the_face_down_security_card() {
        let reg = Registry::new(vec![&CARD, &ZAX]);
        let mut g = main_game();
        g.players[0].hand = vec![];
        g.players[0].security = vec![SecCard::down("T-ZAX".into())];
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT23-086".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData {
            cost: ops, then, ..
        }) = CARD.effects[1].test_run(&ctx).expect("no pause")
        else {
            panic!("expected the two-step cost-then-place shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::MoveToHand {
                player: 0,
                zone: CardZone::Security,
                ..
            }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "on the pre-move board hand and trash are empty — the face-down top is no candidate"
        );
    }
}
