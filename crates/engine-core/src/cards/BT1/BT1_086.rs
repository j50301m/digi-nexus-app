//! BT1-086 Matt Ishida（石田ヤマト） — Blue Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 or less memory, set your memory to 3.
//!         [Your Turn] When you play a blue Digimon, you can suspend this Tamer to trash the
//!         bottom digivolution card of 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_086::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt1_086::TARGET_PICK;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

fn on_blue_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        // The triggering play (A4 broadcast) — must be the controller playing a BLUE Digimon.
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller
            || !top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| d.is_digimon() && d.has_color(Color::Blue))
        {
            return false;
        }
        true
    })
}

const ON_BLUE_PLAYED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended. §15-7-5: an empty
        // opponent board only leaves the trash half with nothing to hit — the player still chooses.
        if is_suspended(ctx.game, me) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
                iid: target,
                count: Declared::Fixed(1),
            }]))
        }),
    }),
};

fn security_play(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-086",
    name: "石田ヤマト",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(4),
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
                "[Security] Play this card without paying its memory cost.",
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
                "[Start of Your Turn] If you have 2 or less memory, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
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
                "[Your Turn] When you play a blue Digimon, you can suspend this Tamer to trash the bottom digivolution card of 1 of your opponent's Digimon.",
                "【自分のターン】青の自分のデジモンが登場したとき、このテイマーをレストさせることで、相手のデジモン1体の進化元を、下から1枚破棄する。",
                "【我方回合】當我方藍色數碼寶貝登場時，使此馴獸師休息，並從最下面廢除對方1隻數碼寶貝的進化元卡1張。",
                "【我方的回合】当我方的蓝色数码宝贝登场时，可将此驯兽师转换为休息状态，并丢弃对方1只数码宝贝最下方的1张进化源。",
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
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(on_blue_played_trigger)),
                stages: &ON_BLUE_PLAYED_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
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
        }],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Playing a blue Digimon offers the cost; paying it suspends Matt and trashes the opponent
    // Digimon's bottom digivolution card.
    #[test]
    fn playing_blue_suspends_matt_and_trashes_bottom_digivolution() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3; // afford the blue Digimon
        g.next_iid = 50; // above the manual iids so the played card gets a fresh iid (no collision)
        g.players[0].battle.push(inst(1, &["BT1-086"])); // Matt
        g.players[0].hand = vec!["T-BLUE".into()];
        g.players[1].battle.push(inst(10, &["T-EGG", "T-FOE"])); // a digivolution card to lose
        let mut e = Engine::new(g, &reg);
        // Play the blue Digimon → Matt's [Your Turn] WhenPlayed offers the cost.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // pay the cost
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle[0].suspended,
            "Matt suspended as the cost"
        );
        // iid 10 lost its bottom digivolution card (T-EGG); only T-FOE remains.
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(foe.stack(), vec!["T-FOE".to_string()]);
    }

    // An aura that makes every friendly card ALSO blue on the board (§2-2, the Q1728
    // "gained colour" — a current fact the print cannot see).
    static BLUE_AURA: CardDef = CardDef {
        number: "T-AURA-B",
        name: "Blue Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Blue)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "when you play a blue Digimon" is judged by the played card's CURRENT
    // colour. A printed-red Digimon the board makes blue IS a blue Digimon — Matt offers the
    // suspend cost. (The printed read answered "red" and never asked.)
    #[test]
    fn playing_a_digimon_that_is_blue_only_by_board_effect_offers_the_cost() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE, &EGG, &BLUE_AURA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4; // afford the printed-red FOE (cost 4)
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT1-086"])); // Matt
        g.players[0].battle.push(inst(2, &["T-AURA-B"]));
        g.players[0].hand = vec!["T-FOE".into()]; // printed RED
        g.players[1].battle.push(inst(10, &["T-EGG", "T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true), Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle[0].suspended,
            "the played Digimon is blue NOW, so Matt's cost was offered and paid"
        );
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe");
        assert_eq!(foe.stack(), vec!["T-FOE".to_string()]);
    }

    // box0 [Start of Your Turn]: p1 passes, opening p0's turn with memory already ≤2 (−3 on the
    // p0 axis) — the box sets it to 3.
    #[test]
    fn start_of_turn_sets_memory_to_3_when_low() {
        // `Action::Pass` (§6-5-1) always forces memory to exactly 3 on the receiving side, which
        // would make this box's own "≤2" gate a no-op — so cross the memory marker NATURALLY
        // instead, by having p1 overspend on a play: memory -1 (p1's side) + cost 3 = +2 (p0's
        // side, ≤2), ending p1's turn with that carried-over value (no forced reset).
        let reg = Registry::new(vec![&CARD, &BLUE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT1-086"]));
        g.players[1].hand = vec!["T-BLUE".into()]; // play cost 3
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 1, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.turn, 0,
            "memory crossed to p0's side — the turn handed over"
        );
        assert_eq!(crate::memory_from(c, 0), 3, "memory was set to 3");
    }

    // box2 [Security]: revealed off an attack, this Tamer plays itself for free.
    #[test]
    fn security_plays_itself_for_free() {
        let reg = Registry::new(vec![&CARD, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BLUE"]));
        g.players[1].security = vec!["BT1-086".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(c.players[1].security.is_empty(), "checked");
        assert!(
            c.players[1].trash.is_empty(),
            "NOT trashed — played instead"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT1-086".to_string()]),
            "Matt placed himself as a Tamer for free"
        );
    }

    // §15-7-5 (ruling 99): with NO opponent Digimon the trash half can do nothing, and the
    // suspend is still offered. Saying yes really suspends Matt (a suspended Tamer is a cost
    // other cards read), the trash half is skipped, and no §15-7-2 "not executed" line appears.
    #[test]
    fn the_suspend_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT1-086"]));
        g.players[0].hand = vec!["T-BLUE".into()];
        // p1 has no Digimon at all.
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the suspend cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::Idle,
            "the trash half asks nothing — the opponent has no Digimon"
        );
        let c = e.committed();
        assert!(c.players[0].battle[0].suspended, "the cost really was paid");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-7-2: a Tamer that cannot be suspended pays nothing, so the trash never happens.
    #[test]
    fn a_suspend_locked_matt_trashes_nothing_cannot_be_chosen() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["BT1-086"])));
        g.players[0].hand = vec!["T-BLUE".into()];
        g.players[1].battle.push(inst(10, &["T-EGG", "T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle[0].suspended);
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe");
        assert_eq!(
            foe.stack(),
            vec!["T-EGG".to_string(), "T-FOE".to_string()],
            "the bottom digivolution card stayed"
        );
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("BT1-086")
            )),
            "an unavailable cost is not attempted: {:?}",
            e.events()
        );
    }
}
