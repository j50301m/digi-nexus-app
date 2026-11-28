//! BT14-099 Dark Wings Delusion（闇翼の妄執） — Option / Purple / play 1
//! [Effect]
//!   [Main] Trash the top 3 cards of your deck. Then, 1 of your Digimon with [Devimon] in its name
//!     gains ＜Security A. +1＞ for the turn.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect.
//!
//! References: .

use crate::card_query::catalog::bt14_099 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_099::GRANT_PICK;

fn main_mill_then_grant(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, _| {
            let devimons =
                ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_CONTAINS_1));
            if devimons.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(
                match ctx
                    .pick_from_iids_prompt(devimons, 1, 1, &GRANT_PICK)?
                    .first()
                {
                    Some(iid) => Outcome::Sequence(vec![Op::GrantKeyword {
                        targets: vec![iid.clone()],
                        keyword: Kw::SecurityAttack(1),
                        duration: Duration::ThisTurn,
                    }]),
                    None => Outcome::Nothing,
                },
            )
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-099",
    name: "闇翼の妄執",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] Trash the top 3 cards of your deck. Then, 1 of your Digimon with [Devimon] in its name gains ＜Security A. +1＞ for the turn.",
                "【メイン】自分のデッキの上から3枚破棄する。その後、ターン終了まで、名称に「デビモン」を含む自分のデジモン1体は≪Sアタック+1≫を得る。",
                "【主要】從我方卡組最上面廢除3張卡片。之後，在回合結束前，我方1隻名稱包含「惡魔獸」的數碼寶貝獲得《S攻擊+1》。",
                "【主要】丢弃我方卡组最上方的3张卡牌。此后，直到回合结束为止，我方1只名称中包含“恶魔兽”的数码宝贝获得《安防攻击+1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_mill_then_grant(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_mill_then_grant(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DEVIMON: CardDef = CardDef {
        number: "T-DEVI",
        name: "デビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PUR: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: trash top 3, then a [Devimon] gains ＜Security A. +1＞.
    #[test]
    fn main_mills_then_grants_devimon() {
        let reg = Registry::new(vec![&CARD, &DEVIMON, &PUR, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-DEVI")); // a [Devimon] (purple §4-22 colour)
        g.players[0].hand = vec!["BT14-099".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let trash_before = g.players[0].trash.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(e.game().players[0].deck.len(), 2);
                    assert_eq!(e.game().players[0].trash.len(), trash_before + 3);
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // 3 milled + the used Option itself (§9-1 used → trashed) = +4.
        assert_eq!(
            c.players[0].trash.len(),
            trash_before + 4,
            "top 3 milled + the used Option"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "the [Devimon] gained ＜Security A. +1＞"
        );
    }

    // [Main]: no [Devimon] in play → only the mill happens.
    #[test]
    fn main_no_devimon_only_mills() {
        let reg = Registry::new(vec![&CARD, &PUR, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-PUR")); // purple §4-22, NOT a [Devimon]
        g.players[0].hand = vec!["BT14-099".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let trash_before = g.players[0].trash.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // 3 milled + the used Option itself (§9-1 used → trashed) = +4.
        assert_eq!(
            c.players[0].trash.len(),
            trash_before + 4,
            "top 3 milled + the used Option"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "no [Devimon] → no grant"
        );
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK99",
        name: "Attackmon99",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [Security]: activate the [Main] effect — mill top 3 of the security owner's own deck, then grant.
    #[test]
    fn security_activates_main_mills_and_grants_devimon() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &DEVIMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-ATK99"));
        g.players[0].battle.push(inst(2, "T-DEVI")); // security owner's own [Devimon]
        g.players[0].security = vec!["BT14-099".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let trash_before = g.players[0].trash.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(e.game().players[0].deck.len(), 2);
                    assert_eq!(e.game().players[0].trash.len(), trash_before + 3);
                    e.answer_choice(Answer::Iids(vec![2]))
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
            c.players[0].trash.len() >= trash_before + 3,
            "top 3 of the security owner's own deck milled"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::SecurityAttack(1)),
            "the [Devimon] gained ＜Security A. +1＞"
        );
    }

    #[test]
    fn zero_or_partial_mill_still_grants() {
        let reg = Registry::new(vec![&CARD, &DEVIMON, &FILLER]);
        for n in 0..=2 {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 10;
            g.players[0].battle.push(inst(1, "T-DEVI"));
            g.players[0].hand = vec!["BT14-099".into()];
            g.players[0].deck = vec!["T-FILL".into(); n];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            assert!(e.game().players[0].deck.is_empty());
            assert_eq!(e.game().players[0].trash.len(), n);
            assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
            assert!(crate::has_keyword(
                e.committed(),
                &reg,
                1,
                Property::SecurityAttack(1)
            ));
        }
    }
}
