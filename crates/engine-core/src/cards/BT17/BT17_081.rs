//! BT17-081 Tai Kamiya & Matt Ishida（八神太一＆石田ヤマト） — Tamer / Red·Blue / play cost 4.
//! [Effect]
//!   [All Turns] When one of your Digimon is played or digivolves, by suspending this Tamer, if you
//!     have a Digimon with [Greymon] in its name, gain 1 memory. If you have one with [Garurumon] in
//!     its name, gain 1 memory.
//!   [End of Your Turn] [Once Per Turn] 1 of your Digimon with [Omnimon] in its name may attack a
//!     player.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q2855, Q2856, Q2857, Q2858, Q2859, §15-7.

use crate::card_query::catalog::bt17_081 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_081::ATTACK_PICK;
use crate::decision::prompt::catalog::bt17_081::SUSPEND_GATE;

const PLAYED_OR_DIGIVOLVED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // "one of YOUR Digimon is played or digivolves" — scope via the event's player/owner.
        if your_played_or_digivolved(ctx).is_empty() {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 cost = suspend THIS Tamer (Q2856: still triggers even if the played Digimon is gone;
        // the suspend is the cost, the memory is gated on the live HAVE-check).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // Independent clauses (Q2855 = both / Q2856 = the removed clause yields 0).
            let have = |needle: &crate::NameRef| {
                ctx.all_digimons(Filter::your_digimon())
                    .into_iter()
                    .any(|iid| ctx.matches_name(&iid, needle))
            };
            let gain = i32::from(have(&crate::card_query::catalog::bt17_081::NAME_CONTAINS_1))
                + i32::from(have(&crate::card_query::catalog::bt17_081::NAME_CONTAINS_2));
            if gain == 0 {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: gain,
            }]))
        }),
    }),
};

fn end_of_turn_omnimon_attack(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of YOUR Turn]
    }
    // "1 of your Digimon with [Omnimon] in its name MAY attack a player." Optional labeled pick (the
    // attack is the optional benefit — an "up to 1" style: pick 0 or 1, label-only, no separate gate).
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            ctx.matches_name(iid, &query::NAME_CONTAINS_OMNIMON)
                && ctx.can_effect_attack(iid, OptionalAttackScope::Player)
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(cands, 0, 1, &ATTACK_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing); // declined
    };
    // §16-16 turn-end gate waived (this IS the end-of-turn window); §11 legality otherwise (Q2857).
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker,
        scope: OptionalAttackScope::Player,
        end_of_turn: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-081",
    name: "八神太一＆石田ヤマト",
    card_type: CardType::Tamer,
    colors: &[Color::Red, Color::Blue],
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
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your Digimon with [Omnimon] in its name may attack a player.",
                "【自分のターン終了時】[ターンに1回]名称に「オメガモン」を含む自分のデジモン1体でプレイヤーにアタックできる。",
                "【我方回合結束時】［每回合1次］可使用我方1隻名稱包含「奧米加獸」的數碼寶貝攻擊玩家。",
                "【我方的回合结束时】[每回合1次]可以用我方1只名称中包含“奥米加兽”的数码宝贝攻击玩家。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When one of your Digimon is played or digivolves, by suspending this Tamer, if you have a Digimon with [Greymon] in its name, gain 1 memory. If you have one with [Garurumon] in its name, gain 1 memory.",
                "【お互いのターン】自分のデジモンが登場/進化したとき、このテイマーをレストさせることで、名称に「グレイモン」を含む自分のデジモンがいるなら、メモリー+1。名称に「ガルルモン」を含む自分のデジモンがいるなら、メモリー+1。",
                "【雙方回合】我方數碼寶貝登場/進化時，使此馴獸師休息，若場上存在我方名稱包含「暴龍獸」的數碼寶貝，記憶體+1。若場上存在我方名稱包含「加魯魯獸」的數碼寶貝，記憶體+1。",
                "【双方的回合】当我方的数码宝贝登场/进化时，可将此驯兽师转换为休息状态，若我方场上存在名称中包含“暴龙兽”的数码宝贝，则内存值+1。e若我方场上存在名称中包含“加鲁鲁兽”的数码宝贝，则内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayedOrYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAYED_OR_DIGIVOLVED_STAGES,
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| end_of_turn_omnimon_attack(ctx),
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

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GARURUMON: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OMNIMON: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns]: playing a Digimon, with both a [Greymon] and a [Garurumon] on board → suspend, +2 memory (Q2855).
    #[test]
    fn play_with_both_lines_gains_two() {
        let reg = Registry::new(vec![&CARD, &SRC, &GREYMON, &GARURUMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-081"])); // reactor (unsuspended)
        g.players[0].battle.push(inst(2, &["T-GREY"]));
        g.players[0].battle.push(inst(3, &["T-GARU"]));
        g.players[0].hand = vec!["T-SRC".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer suspended (cost)"
        );
        // net = -3 (Srcmon play cost) + 2 (both clauses).
        assert_eq!(
            c.memory - before,
            -3 + 2,
            "+2 memory from both name clauses"
        );
    }

    // [All Turns]: only a [Greymon] → +1 memory.
    #[test]
    fn play_with_one_line_gains_one() {
        let reg = Registry::new(vec![&CARD, &SRC, &GREYMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-081"]));
        g.players[0].battle.push(inst(2, &["T-GREY"]));
        g.players[0].hand = vec!["T-SRC".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.memory - before,
            -3 + 1,
            "+1 memory from the single name clause"
        );
    }

    // [End of Your Turn]: a [Omnimon] attacks the player (the security check fires).
    #[test]
    fn end_of_turn_omnimon_attacks_player() {
        let reg = Registry::new(vec![&CARD, &OMNIMON, &FILL]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 3;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT17-081"]));
            g.players[0].battle.push(inst(2, &["T-OMNI"]));
            g.players[1]
                .battle
                .push(inst(3, &["T-FILL"]).with_suspended(true));
            g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
            g.players[1].deck = vec!["T-FILL".into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Pass);
            let mut saw_pick = false;
            for _ in 0..30 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { options, min, .. } => {
                        assert_eq!(d.prompt.label.as_ref(), Some(ATTACK_PICK.text()));
                        assert_eq!(options, vec![2]);
                        assert_eq!(min, 0);
                        saw_pick = true;
                        e.answer_choice(Answer::Iids(if accept { vec![2] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    DecisionKind::ChooseMode { .. } => {
                        assert_eq!(
                            d.prompt.intent,
                            PickIntent::Breeding,
                            "there is no Digimon target or second attack gate"
                        );
                        e.answer_choice(Answer::Number(0))
                    }
                    other => panic!("unexpected question: {other:?}"),
                };
            }
            assert!(saw_pick);
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            let attacks: Vec<_> = e
                .events()
                .iter()
                .filter_map(|event| match event {
                    ClientEvent::AttackDeclared {
                        attacker,
                        target,
                        switched: false,
                        ..
                    } => Some((attacker, target)),
                    _ => None,
                })
                .collect();
            assert_eq!(attacks.len(), usize::from(accept));
            if accept {
                assert_eq!(attacks[0].0.iid, Some(2));
                assert!(attacks[0].1.is_none(), "only the player can be attacked");
            }
            assert_eq!(c.players[1].security.len(), 2 - usize::from(accept));
            assert!(c.players[1].battle.iter().any(|i| i.iid == 3));
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap()
                    .suspended,
                accept
            );
        }
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT17-081".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-081")),
            "Tai & Matt was played from security for free"
        );
    }
}
