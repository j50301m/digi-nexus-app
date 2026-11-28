//! EX2-066 Offensive Plug-In A（攻撃プラグインA） — Option / Red / play cost 2.
//! Effect: While you have a Tamer in play, you may use this card without meeting its color
//!         requirements.
//!         [Main] 1 of your Digimon gains ＜Security Attack +1＞ (This Digimon checks 1 additional
//!         security card.) for the turn.
//! Inherited: (none)
//! Security: [Security] Reveal the top 3 cards of your deck. Add 1 Tamer card among them to your
//!         hand. Place the remaining cards at the bottom of your deck in any order. Then, add this
//!         card to your hand.
//!
//! Whole-card ownership. Boxes:
//!
//! References: §4-22.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_066::BUFF_PICK;
use crate::decision::prompt::catalog::ex2_066::SEC_TAMER_PICK;

fn main_grant_security_attack(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

fn security_reveal_add_tamer(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |r| r.card_type() == CardType::Tamer,
                &SEC_TAMER_PICK,
            )?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand_offsets)],
                    rest: RevealRemainder::DeckBottom,
                },
                // "Then, add this card to your hand."
                Op::ReturnThisSecurityCard,
            ]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-066",
    name: "攻撃プラグインA",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    color_waiver: Some(tamer_color_waiver),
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
                "[Main] 1 of your Digimon gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
                "【メイン】このターンの間、自分のデジモン1体は≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【主要】此回合內，我方1隻數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【主要】本回合中，我方的1只数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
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
                "[Security] Reveal the top 3 cards of your deck. Add 1 Tamer card among them to your hand. Place the remaining cards at the bottom of your deck in any order. Then, add this card to your hand.",
                "【セキュリティ】自分のデッキの上から3枚オープンする。その中のテイマーカード1枚を手札に加える。残ったカードは自分のデッキの下に好きな順番で戻す。その後、このカードを手札に加える。",
                "【安全區】從我方卡組最上面翻開3張卡片。將其中1張馴獸師卡加入手牌。其餘卡片依任意順序放回我方卡組下面。之後，將這張卡片加入手牌。",
                "【安防】翻开我方卡组最上方的3张卡牌。将其中的1张驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant_security_attack(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_reveal_add_tamer(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DIGI: CardDef = CardDef {
        number: "T-DIGI",
        name: "Digimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // box0 [Main]: a chosen Digimon gains ＜Security Attack +1＞ for the turn.
    #[test]
    fn main_grants_security_attack() {
        let reg = Registry::new(vec![&CARD, &DIGI, &TAMER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-TAM"])); // Tamer (colour waiver)
        g.players[0].battle.push(inst(2, &["T-DIGI"])); // the buff target
        g.players[0].hand = vec!["EX2-066".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 2, Property::SecurityAttack(1)),
            "the chosen Digimon gained ＜Security Attack +1＞"
        );
    }

    // box1 [Security]: when p0 attacks and flips this Option in p1's security, p1 reveals the top 3
    // of THEIR deck, adds the Tamer among them to hand, rest to the deck bottom, then adds this
    // Option to hand.
    #[test]
    fn security_adds_tamer_and_self_to_hand() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FILLER]);
        let mut g = game();
        // p1 (defender) security holds the Option; p1's deck top (tail) = the Tamer.
        g.players[1].security = vec!["EX2-066".into()];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-TAM".into()];
        // p0 attacker hitting the player, forcing a security check.
        let mut atk = inst(2, &["T-FILL"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // pick Tamer
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-TAM"),
            "the revealed Tamer was added to hand"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "EX2-066"),
            "the Option itself was added to hand"
        );
    }
}
