//! BT23-078 Gorou Matayoshi（又吉五郎） — Tamer / Red / play cost 3 / [CS].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Your Turn] When your Digimon are played or digivolve, if any of them have [Avian], [Bird],
//!     [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of their traits or the
//!     [CS] trait, by returning this Tamer to the hand, 1 of your Digimon gets +3000 DP for the
//!     turn. Then, 1 of your Digimon may attack.
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q5353 — the part after "then" needs the "by" condition met: no return → neither the +3000
//!   nor the attack.
//!
//! References: Q2698, Q5220, Q5221.

use crate::card_query::catalog::bt23_078 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_078::DP_PICK;
use crate::decision::prompt::catalog::bt23_078::RETURN_GATE;

use crate::decision::prompt::catalog::bt23_078::ATTACKER_PICK;

/// The trigger pool (Q5220/Q5221 reading): 「特徴に「鳥」/「獣」を含むか特徴に「CS」を持つ」.
/// 水棲哺乳類型 contains neither fragment — the English "other than [Sea Animal]".
fn qualifying_traits(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD)
        || d.matches_trait(&query::TRAIT_CONTAINS_BEAST_ANIMAL_SOVEREIGN)
        || d.matches_trait(&query::TRAIT_EXACT_CS)
}

/// `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[Your Turn]` (`When::WhenPlayedOrYouDigivolve`): a qualifying Digimon of yours was played or
/// digivolved — by returning this Tamer to the hand, +3000 to 1 of your Digimon; then 1 may attack.
const ON_PLAYED_OR_DIGIVOLVED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        // "your Digimon are played or digivolve" — scope the event's subject to YOUR side (M4 idiom).
        if !your_played_or_digivolved(ctx).into_iter().any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| qualifying_traits(&d))
        }) {
            return false;
        }
        // The +3000 target is read in the continuation (§15-7-5). The pool is never empty anyway: the
        // Digimon that triggered this is one of yours and is standing on the field.
        // Q5353: the "by" gate — no return, no +3000, no attack.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToHand),
        benefit: &EffectStage::Process(|ctx, _input| {
            let mut ops: Vec<Op> = Vec::new();
            // The DP target is chosen after the return cost.
            let yours = ctx.all_digimons(Filter::your_digimon());
            if let Some(target) = ctx
                .pick_from_iids_prompt(yours, 1, 1, &DP_PICK)?
                .first()
                .cloned()
            {
                ops.push(Op::ModifyDp {
                    iid: target,
                    delta: 3000,
                    duration: Duration::ThisTurn,
                });
            }
            if ops.is_empty() {
                attack_after_buff(ctx)
            } else {
                Ok(Outcome::then_sequence(ops, |ctx, _| attack_after_buff(ctx)))
            }
        }),
    }),
};

fn attack_after_buff(ctx: &Ctx) -> RunResult {
    // Q2698: no attack within an attack. Read candidates after the DP change.
    if ctx.game.current_attack().is_none()
        && let Some(attacker) = ctx
            .pick_from_iids_prompt(
                ctx.all_digimons(Filter::your_digimon()),
                0,
                1,
                &ATTACKER_PICK,
            )?
            .first()
            .cloned()
    {
        return Ok(Outcome::Sequence(vec![Op::EndOfTurnAttack {
            attacker,
            suspend: true,
        }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT23-078",
    name: "又吉五郎",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::CS],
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
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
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
                "[Your Turn] When your Digimon are played or digivolve, if any of them have [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of their traits or the [CS] trait, by returning this Tamer to the hand, 1 of your Digimon gets +3000 DP for the turn. Then, 1 of your Digimon may attack.",
                "【自分のターン】自分のデジモンが登場/進化したとき、そのデジモンが特徴に「鳥」/「獣」を含むか特徴に「CS」を持つなら、このテイマーを手札に戻すことで、ターン終了まで、自分のデジモン1体をDP+3000。その後、自分のデジモン1体でアタックできる。",
                "【我方回合】我方數碼寶貝登場/進化時，若該數碼寶貝含有「鳥」/「獸」特徵或擁有「CS」特徵，將此馴獸師放回手牌，在回合結束前，我方1隻數碼寶貝的DP值+3000。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝的特征中包含“鸟”/“兽”或拥有“CS”特征，则可将此驯兽师放回到手牌中，直到回合结束为止，我方1只数码宝贝的DP+3000。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayedOrYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAYED_OR_DIGIVOLVED_STAGES,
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

    static BEAST3: CardDef = CardDef {
        number: "T-B3",
        name: "Beastmon Jr",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    static SEA3: CardDef = CardDef {
        number: "T-SEA",
        name: "Seamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    // A pre-placed able attacker (entered on an earlier turn).
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // [Start of Your Main Phase]: the opponent has a Digimon → gain 1 memory.
    #[test]
    fn start_of_main_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.phase = Phase::Breeding; // AdvancePhase → Main fires the trigger
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["BT23-078"]));
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "gained 1 memory");
    }

    // [Your Turn]: a [Beast] Digimon is played → return the Tamer, +3000 to the played Digimon
    // (the attack declined).
    #[test]
    fn qualifying_play_returns_tamer_and_buffs() {
        let reg = Registry::new(vec![&CARD, &BEAST3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-078"]));
        g.players[0].hand = vec!["T-B3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            if label.as_ref() == Some(&ATTACKER_PICK) {
                assert_eq!(crate::effective_dp(e.game(), &reg, 50), 6000);
                assert!(e.game().players[0].hand.iter().any(|c| c == "BT23-078"));
            }
            r = match d.kind.selection_kind().clone() {
                // Return gate — yes; attack gate — no (Q5353's "by" was paid, only the attack is
                // declined).
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(label.as_ref() == Some(&RETURN_GATE)))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![50])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT23-078"),
            "the Tamer returned to the hand (the cost)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "it left the battle area"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 50),
            6000,
            "the played Digimon got +3000 for the turn"
        );
    }

    // "Then, 1 of your Digimon may attack." — a pre-placed able Digimon attacks the player and
    // checks security (the EndOfTurnAttack suspend-on-declare flavour).
    #[test]
    fn attack_half_declares_a_real_attack() {
        let reg = Registry::new(vec![&CARD, &BEAST3, &ATK, &SEC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-078"]));
        g.players[0].battle.push(inst(2, &["T-ATK"]));
        g.players[0].hand = vec!["T-B3".into()];
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&ATTACKER_PICK) => {
                    // The freshly played Digimon (iid 50) has summoning sickness — attack with
                    // the pre-placed one.
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![50])),
                // The attack-target choice (decline / player / …): pick the player half.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].security.is_empty(),
            "the granted attack resolved (the security check happened)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the attacker suspended on declaration (suspend: true flavour)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT23-078"),
            "the Tamer returned"
        );
    }

    // Q5353: declining the return means NO +3000 and NO attack.
    #[test]
    fn declining_the_return_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BEAST3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-078"]));
        g.players[0].hand = vec!["T-B3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Tamer stayed (the cost was declined)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 50),
            3000,
            "no +3000 without the return (Q5353)"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-OPP"]));
        g.players[0].security = vec!["BT23-078".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-078")),
            "Gorou Matayoshi played from security for free"
        );
    }

    // "other than [Sea Animal]": a [Sea Animal]-only play never triggers the box.
    #[test]
    fn sea_animal_play_is_silent() {
        let reg = Registry::new(vec![&CARD, &SEA3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-078"]));
        g.players[0].hand = vec!["T-SEA".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no gate — [Sea Animal] does not satisfy the trait pool"
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the Tamer stayed"
        );
    }
}
