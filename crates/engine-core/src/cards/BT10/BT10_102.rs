//! BT10-102 Pyon Dump（ピョンダンプ） — Green Option, play cost 2.
//! Effect: [Main] 1 of your Digimon gains ＜Piercing＞ for the turn. Then, if you have a Digimon in
//!         play with [Angoramon] in its name or with [Angoramon] in its digivolution cards, suspend 1
//!         of your opponent's Digimon.
//! Inherited: (none)
//! Security: [Security] Suspend 1 of your opponent's Digimon. Then, add this card to its owner's hand.
//!
//! Whole-card ownership. Boxes:
//! - `[Main]` (`ActiveAt::Hand`): grant ＜Piercing＞ for the turn to 1 of your Digimon
//!   (`Op::GrantKeyword{ Piercing, ThisTurn }`), then a conditional `Op::Suspend` of 1 opponent
//!   Digimon gated on controlling a Digimon with [Angoramon] in its NAME or among its digivolution
//!   cards (a board read — `name_contains` on the top OR on any under-card).
//! - `[Security]` (`ActiveAt::Security`): suspend 1 opponent Digimon, then add this card to the
//!   owner's hand (`Op::ReturnThisSecurityCard`).

use crate::card_query::catalog::bt10_102 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_102::PIERCE_PICK;
use crate::decision::prompt::catalog::bt10_102::SUSPEND_PICK;

/// "a Digimon with [Angoramon] in its name or [Angoramon] in its digivolution cards" — two
/// different name reads in one sentence: §2-3-1-3 containment for the NAME (as the board reads
/// it now,), §2-3-1-2 exact for the digivolution card.
fn controls_angoramon<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    controller: Pid,
) -> bool {
    let registry = registry.read_registry();

    game.battle(controller).any(|inst| {
        top_card_def(game, registry, inst.iid()).is_some_and(|d| d.is_digimon())
            && (inst
                .under_cards(registry)
                .any(|(_, d)| query::NAME_EXACT_ANGORAMON.matches(&d))
                || top_card_def(game, registry, inst.iid())
                    .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_ANGORAMON)))
    })
}

fn main_pyon(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "1 of your Digimon gains ＜Piercing＞ for the turn."
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PIERCE_PICK)? {
        ops.push(Op::GrantKeyword {
            targets: vec![iid],
            keyword: Kw::Piercing,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        suspend_after_grant(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            suspend_after_grant(ctx)
        }))
    }
}

fn suspend_after_grant(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, if you have an [Angoramon] Digimon (name or stack), suspend 1 opponent Digimon."
    if controls_angoramon(ctx.game, ctx.registry, ctx.controller)
        && let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    {
        ops.push(Op::Suspend { iid });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn security_pyon(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        ops.push(Op::Suspend { iid });
    }
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-102",
    name: "ピョンダンプ",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend 1 of your opponent's Digimon. Then, add this card to its owner's hand.",
                "【セキュリティ】相手のデジモン1体をレストさせる。その後、このカードを手札に加える。",
                "【安全區】使對方1隻數碼寶貝休息。之後，將這張卡片加入手牌。",
                "【安防】将对方的1只数码宝贝转换为休息状态。此后，此卡牌加入手牌。",
            ),
        },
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
                "[Main] 1 of your Digimon gains ＜Piercing＞ for the turn. (When this Digimon attacks and deletes an opponent's Digimon, it performs any security checks it normally would.) Then, if you have a Digimon in play with [Angoramon] in its name or with [Angoramon] in its digivolution cards, suspend 1 of your opponent's Digimon.",
                "【メイン】このターンの間、自分のデジモン1体は≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）を得る。その後、名称に「アンゴラモン」を含むか、進化元に「アンゴラモン」を持つ自分のデジモンがいるとき、相手のデジモン1体をレストさせる。",
                "【主要】此回合內，我方1隻數碼寶貝獲得《貫通》（此數碼寶貝進行攻擊的對戰階段消滅對方數碼寶貝時，在攻擊結束前將進行確認）。之後，場上存在我方名稱包含「安哥拉獸」、或進化元中有「安哥拉獸」的數碼寶貝時，使對方1隻數碼寶貝休息。",
                "【主要】本回合中，我方的1只数码宝贝获得《贯通》（当此数码宝贝进行攻击的战斗中仅有对方的数码宝贝被消灭时，在攻击结束前进行判定）效果。此后，当我方场上存在名称中包含“安哥拉兽”或进化源中持有“安哥拉兽”的数码宝贝时，将对方的1只数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_pyon(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_pyon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ANGO: CardDef = CardDef {
        number: "T-ANGO",
        name: "アンゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main] with an [Angoramon] in a stack: grant ＜Piercing＞ AND suspend an opponent Digimon.
    #[test]
    fn main_pierces_and_suspends_with_angoramon() {
        let reg = Registry::new(vec![&CARD, &GREEN, &ANGO, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-102".into()];
        // GREEN over an [Angoramon] under-card → satisfies the "in digivolution cards" gate.
        g.players[0].battle.push(inst(1, &["T-ANGO", "T-GRN"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(
                        crate::has_keyword(e.game(), &reg, 1, Property::Piercing),
                        "grant before suspend question"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "the chosen Digimon gained ＜Piercing＞"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opponent Digimon suspended"
        );
    }

    // [Main] without an [Angoramon]: ＜Piercing＞ only, no suspend.
    #[test]
    fn main_no_suspend_without_angoramon() {
        let reg = Registry::new(vec![&CARD, &GREEN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-102".into()];
        g.players[0].battle.push(inst(1, &["T-GRN"])); // no [Angoramon] anywhere
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(crate::has_keyword(c, &reg, 1, Property::Piercing));
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "no suspend without [Angoramon]"
        );
    }

    // [Security]: suspend an opponent Digimon, then add this card to the owner's hand.
    #[test]
    fn security_suspends_and_returns_self() {
        let reg = Registry::new(vec![&CARD, &GREEN, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-GRN"])); // p1 attacker
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[0].security = vec!["BT10-102".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "[Security] suspended opponent"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT10-102"),
            "the Option was added to the owner's hand"
        );
    }
}
