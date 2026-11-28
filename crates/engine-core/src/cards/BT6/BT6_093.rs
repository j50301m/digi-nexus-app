//! BT6-093 Judgement of the Blade（轍剣成敗） — Red Option, play cost 1.
//! Effect: [Main] 1 of your Digimon with [Huckmon] in its name or [Royal Knight] in its type can
//!         attack your opponent's unsuspended Digimon for the turn.
//! Inherited: (none)
//! Security: [Security] You may play 1 Digimon card with [Sistermon] in its name from your hand or
//!           trash without paying its memory cost. Then, add this card to your hand.
//!
//! References: §13.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_093::ATTACK_PICK;
use crate::decision::prompt::catalog::bt6_093::SECURITY_PLAY_GATE;

fn main_allow_attack(ctx: &Ctx) -> RunResult {
    // "1 of your Digimon with [Huckmon] in its name or [Royal Knight] in its type" — build the
    // candidate set by hand (the OR is beyond `Filter`).
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                huckmon_or_rk(
                    &d,
                    &crate::card_query::catalog::bt6_093::NAME_CONTAINS_1,
                    &crate::card_query::catalog::bt6_093::TRAIT_EXACT_1,
                )
            })
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &ATTACK_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::AllowAttackUnsuspended {
        iid: target,
        scope: AttackUnsuspendedScope::Any,
        duration: Duration::ThisTurn,
    }]))
}

fn security(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    if let Outcome::Sequence(play) = play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |argument_0| {
            sistermon_digimon(
                &argument_0,
                &crate::card_query::catalog::bt6_093::NAME_CONTAINS_2,
            )
        },
        &SECURITY_PLAY_GATE,
    )? {
        ops.extend(play);
    }
    // "Then, add this card to your hand." — always (independent of the optional play above).
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-093",
    name: "轍剣成敗",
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
                "[Main] 1 of your Digimon with [Huckmon] in its name or [Royal Knight] in its type can attack your opponent's unsuspended Digimon for the turn.",
                "【メイン】名称に「ハックモン」を含むか特徴に「ロイヤルナイツ」を持つ自分のデジモン1体は、このターンの間、アクティブ状態の相手のデジモンにもアタックできる。",
                "【主要】我方1隻名稱包含「哈克獸」或擁有「皇家騎士」特徵的數碼寶貝，在這個回合，也可攻擊對方活動狀態的數碼寶貝。",
                "【主要】本回合中，我方1只名称中包含“哈克兽”或拥有“皇家骑士”特征的数码宝贝也可以攻击对方处于活跃状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 Digimon card with [Sistermon] in its name from your hand or trash without paying its memory cost. Then, add this card to your hand.",
                "【セキュリティ】自分の手札かトラッシュから、名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方的手牌或廢卡區中，1張名稱包含「修女獸」的數碼寶貝卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌或废弃区中，不支付费用登场1张名称中包含“修女兽”的数码宝贝卡牌。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_allow_attack(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HUCKMON: CardDef = CardDef {
        number: "T-HUCK",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SISTERMON: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ブラン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: grant a [Huckmon] the unsuspended-attack permission → it can attack an UNSUSPENDED
    // opponent Digimon (normally illegal §11-2).
    #[test]
    fn main_lets_huckmon_attack_unsuspended() {
        let reg = Registry::new(vec![&CARD, &HUCKMON, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-HUCK"], false));
        g.players[0].hand = vec!["BT6-093".into()];
        g.players[1].battle.push(stack_of(20, &["T-OPP"], false)); // UNSUSPENDED opp Digimon
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        // The Huckmon may now attack the unsuspended opp Digimon.
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(20),
                })
        );
    }

    // [Security]: play a [Sistermon] from hand free, then the Option goes to hand (not trashed).
    #[test]
    fn security_plays_sistermon_then_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &SISTERMON, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // attacker is p1
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(stack_of(1, &["T-OPP"], false));
        g.players[0].security = vec!["BT6-093".into()];
        g.players[0].hand = vec!["T-SIS".into()]; // a Sistermon to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-SIS".to_string()]),
            "the Sistermon was played"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT6-093"),
            "the Option returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT6-093"),
            "not trashed"
        );
    }
}
