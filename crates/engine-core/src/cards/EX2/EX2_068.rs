//! EX2-068 High-Speed Plug-In D（高速プラグインD） — Option / Blue / play 2. NO trait row: the card prints none, and
//!   "Plug-In" is part of its NAME, not a type.
//! [Effect]
//!   While you have a Tamer in play, you may use this card without meeting its color requirements.
//!   [Main] For the turn, 1 of your Digimon gains ＜Jamming＞ (This Digimon can't be deleted in
//!     battles against Security Digimon) and can't be blocked by your opponent's Digimon.
//! [Inherited] (none)
//! [Security] [Security] ＜Draw 1＞. (Draw 1 card from your deck.) Then, add this card to your hand.
//!
//! References: §12-1-1, §4-22.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_068::TARGET_PICK;

fn main_grant(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &TARGET_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Jamming,
            duration: Duration::ThisTurn,
        },
        Op::Restrict {
            iid: target,
            restriction: Restriction::Unblockable,
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-068",
    name: "高速プラグインD",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    color_waiver: Some(tamer_color_waiver),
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
                "[Security] ＜Draw 1＞. (Draw 1 card from your deck.) Then, add this card to your hand.",
                "【セキュリティ】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、このカードを手札に加える。",
                "【安全區】《1抽》（從我方的卡組中抽取1張卡片）。之後，將這張卡片加入手牌。",
                "【安防】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，此卡牌加入手牌。",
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
                "[Main] For the turn, 1 of your Digimon gains ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon) and can't be blocked by your opponent's Digimon.",
                "【メイン】このターンの間、自分のデジモン1体は≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）を得て、相手のデジモンにブロックされない。",
                "【主要】此回合內，我方1隻數碼寶貝獲得《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅），不會遭到對方的數碼寶貝格擋。",
                "【主要】本回合中，我方的1只数码宝贝获得《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）效果，不会被对方的数码宝贝阻挡。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![
                        Op::Draw {
                            player: ctx.controller,
                            n: 1,
                        },
                        Op::ReturnThisSecurityCard,
                    ]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &BLUE, &RED, &TAMER, &FILL])
    }

    // [Main]: target one of your Digimon → it gains ＜Jamming＞ and Unblockable for the turn.
    #[test]
    fn main_grants_jamming_and_unblockable() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX2-068".into()];
        g.players[0].battle.push(inst(1, &["T-BLU"])); // blue source + target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Jamming),
            "gained ＜Jamming＞"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable)),
            "gained Unblockable"
        );
    }

    // Colour-requirement waiver: with only a (red) Tamer in play and no blue source, the blue
    // option is still usable.
    #[test]
    fn tamer_waives_colour_requirement() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX2-068".into()];
        g.players[0].battle.push(inst(1, &["T-TAM"])); // red Tamer → waiver, no blue source
        g.players[0].battle.push(inst(2, &["T-RED"])); // a red Digimon target
        // The Tamer waives the blue colour requirement, so the use is legal and offered.
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "the Tamer waives the blue colour requirement"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            2,
            Property::Jamming
        ));
    }

    // [Security]: draw 1 then add this card to hand.
    #[test]
    fn security_draws_then_returns_to_hand() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-RED"]));
        g.players[0].security = vec!["EX2-068".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // drew 1 + returned the option itself = +2 in hand.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 2,
            "drew 1 and returned the card"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX2-068"),
            "the option is in hand"
        );
    }
}
