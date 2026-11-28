//! BT4-098 Atomic Inferno（ブラフマストラ） — Red Option, play cost 1.
//! Effect: [Main] 1 of your Digimon with [Hybrid] in its form gets +3000 DP, ＜Security Attack +1＞
//!           (This Digimon checks 1 additional security card), and "[Your Turn] When this Digimon is
//!           blocked, gain +3 memory" for the turn.
//! Inherited: (none)
//! Security: [Security] All of your Digimon gain ＜Security Attack +1＞ until the end of your next
//!           turn.
//!
//! References: Q1254, Q1255, §16-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_098::BUFF_PICK;

fn main_buff_hybrid(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::your_digimon().form(Form::Hybrid), false, &BUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: target.clone(),
            delta: 3000,
            duration: Duration::ThisTurn,
        },
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        },
        Op::GrantEffect {
            targets: vec![target],
            source: "BT4-098".to_string(),
            effect_idx: 1, // the granted [Your Turn] WhenBlocked body below
            expires: Duration::ThisTurn,
        },
    ]))
}

fn granted_when_blocked(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 3,
    }]))
}

fn security_aura(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0, // M8 shape: keyword-only aura (no DP, unconditional)
        keyword: Some(Kw::SecurityAttack(1)),
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Own,
        duration: Duration::UntilEndOfYourNextTurn,
        immunity: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-098",
    name: "ブラフマストラ",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your Digimon with [Hybrid] in its form gets +3000 DP, ＜Security Attack +1＞ (This Digimon checks 1 additional security card), and \"[Your Turn] When this Digimon is blocked, gain +3 memory\" for the turn.",
                "【メイン】このターンの間、特徴に「ハイブリッド体」を持つ自分のデジモン1体のDPを+3000し、≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）と「【自分のターン】このデジモンがブロックされたとき、メモリーを+3する。」の効果を得る。",
                "【主要】此回合內，我方1隻擁有「混合體」特徵的數碼寶貝的DP值+3000，並獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）和「【我方回合】此數碼寶貝遭到格擋時，記憶體+3。」的效果。",
                "【主要】本回合中，我方1只拥有“混合体”特征的数码宝贝DP+3000，并获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）和“【我方的回合】当此数码宝贝被阻挡时，内存值+3。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] All of your Digimon gain ＜Security Attack +1＞ (This Digimon checks 1 additional security card) until the end of your next turn.",
                "【セキュリティ】次の自分のターン終了時まで自分のデジモン全ては、≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【安全區】在下一個我方回合結束前，我方全體數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【安防】直到下个我方的回合结束时为止，我方的所有数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon is blocked, gain +3 memory",
                "【自分のターン】このデジモンがブロックされたとき、メモリーを+3する。",
                "【我方回合】此數碼寶貝遭到格擋時，記憶體+3。",
                "【我方的回合】当此数码宝贝被阻挡时，内存值+3。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_buff_hybrid(ctx),
        }),
        Effect::new(
            When::WhenBlocked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_when_blocked(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_aura(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ROOKIE: CardDef = CardDef {
        number: "T-RKE",
        name: "Rookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Rookie,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: only a [Hybrid]-form Digimon is a target; the buff grants +3000 + ＜Sec A.+1＞.
    #[test]
    fn main_buffs_hybrid_only() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &ROOKIE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-HYB"])); // a Hybrid (eligible)
        g.players[0].battle.push(stack_of(2, &["T-RKE"])); // a Rookie (NOT eligible)
        g.players[0].hand = vec!["BT4-098".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(
                    options.contains(&1) && !options.contains(&2),
                    "only the Hybrid"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 1), 8000, "5000 + 3000");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "＜Sec A.+1＞ granted"
        );
    }

    // [Main] granted body (Q1254): when the buffed Hybrid is BLOCKED, gain +3 memory.
    #[test]
    fn buffed_hybrid_gains_memory_when_blocked() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &BLOCKER, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // Memory must stay on p0's side after the cost-1 option, else §16-16 would end the turn
        // and forbid the (non-＜Blitz＞) attack below.
        g.memory = 5;
        g.next_iid = 20;
        let mut atk = stack_of(1, &["T-HYB"]);
        atk.entered_turn = 0; // not summoning-sick
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["BT4-098".into()];
        g.players[1].battle.push(stack_of(2, &["T-BLK"])); // an opponent ＜Blocker＞
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        // Use Atomic Inferno on the Hybrid (memory 5 - 1 = 4, then the buff picks).
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let mem_after_use = e.committed().memory;
        // The Hybrid attacks the player; the opponent blocks with the ＜Blocker＞ → granted +3 memory.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // declare the block
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.memory,
            mem_after_use + 3,
            "gained +3 memory when blocked (Q1254)"
        );
    }

    // [Security] (M13): all of your Digimon — including a later-entering one — gain ＜Sec A.+1＞.
    #[test]
    fn security_grants_aura_to_all_and_later_digimon() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0; the security resolves on p0's side
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-SEC"])); // an existing p0 Digimon
        g.players[0].security = vec!["BT4-098".into()];
        g.players[1].battle.push(stack_of(10, &["T-SEC"])); // p1 attacker (3000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "existing p0 Digimon gained the aura ＜Sec A.+1＞"
        );
        // A later-entering p0 Digimon also gets the aura (Q1255).
        let mut g2 = c.clone();
        g2.players[0].battle.push(stack_of(2, &["T-HYB"]));
        assert!(
            crate::has_keyword(&g2, &reg, 2, Property::SecurityAttack(1)),
            "a later-entering Digimon also gains the aura (Q1255)"
        );
    }
}
