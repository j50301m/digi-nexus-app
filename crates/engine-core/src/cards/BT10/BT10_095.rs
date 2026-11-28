//! BT10-095 Hero of the Skies!（空舞う勇者！） — Red Option, play cost 2, [Xros Heart].
//! Effect:
//!   [Main] Activate 1 of the effects below. If you have a Digimon with [Shoutmon X5] in its name in
//!     play, activate all of the effects below instead.
//!     ・1 of your Digimon with [Xros Heart] in its traits gains ＜Security Attack +1＞ for the turn.
//!     ・＜Draw 2＞.
//! Security:
//!   [Security] Add this card to its owner's hand.
//!
//! - effect[0] `[Main]`: if a [Shoutmon X5]-name Digimon is in play, run BOTH effects; otherwise a
//!   labeled `pick_mode` chooses 1. Effect (a) grants ＜Security Attack +1＞ to a chosen Xros-Heart
//!   Digimon (a name/trait OR-set, but here a single trait filter suffices); effect (b) ＜Draw 2＞.
//!   Mode (a) is offered only when an Xros-Heart Digimon exists (else mode (b) is the only choice).
//! - effect[1] `[Security]`: add this card to its owner's hand (`Op::ReturnThisSecurityCard`).

use crate::card_query::catalog::bt10_095 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_095::MODE_DRAW2;
use crate::decision::prompt::catalog::bt10_095::MODE_PROMPT;
use crate::decision::prompt::catalog::bt10_095::MODE_SECA;
use crate::decision::prompt::catalog::bt10_095::SECA_TARGET;

/// Effect (a): grant ＜Security Attack +1＞ to a chosen Xros-Heart Digimon (skip if none).
fn grant_sec_attack(ctx: &Ctx, ops: &mut Vec<Op>) -> Result<(), NeedDecision> {
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt10_095::TRAIT_EXACT_1),
        false,
        &SECA_TARGET,
    )? {
        ops.push(Op::GrantKeyword {
            targets: vec![t],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        });
    }
    Ok(())
}

/// "a Digimon with [Shoutmon X5] in its name" — alias-aware.
fn shoutmon_x5(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_SHOUTMON_X5)
}

fn main_effect(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "If you have a [Shoutmon X5]-name Digimon in play, activate ALL."
    let all = controls_field_digimon(ctx.game, ctx.registry, p, |d| shoutmon_x5(d));
    let has_xros_heart = !ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::bt10_095::TRAIT_EXACT_1),
        )
        .is_empty();
    if all {
        grant_sec_attack(ctx, &mut ops)?;
        ops.push(Op::Draw { player: p, n: 2 });
    } else {
        // "Activate 1 of the effects below." Mode (a) only when an Xros-Heart Digimon exists.
        let mode = if has_xros_heart {
            ctx.pick_mode_prompt(&[&MODE_SECA, &MODE_DRAW2], &MODE_PROMPT)?
        } else {
            1 // only ＜Draw 2＞ is meaningful
        };
        if mode == 0 {
            grant_sec_attack(ctx, &mut ops)?;
        } else {
            ops.push(Op::Draw { player: p, n: 2 });
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT10-095",
    name: "空舞う勇者！",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::XROS_HEART],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] Activate 1 of the effects below. If you have a Digimon with [Shoutmon X5] in its name in play, activate all of the effects below instead.・1 of your Digimon with [Xros Heart] in its traits gains ＜Security Attack +1＞ for the turn.・＜Draw 2＞ (Draw 2 cards from your deck.)",
                "【メイン】以下の効果から1つを選んで発揮する。名称に「シャウトモンX5」を含む自分のデジモンがいるとき、代わりに以下の効果全てを発揮する。・このターンの間、特徴に「クロスハート」を持つ自分のデジモン1体は≪セキュリティアタック+1≫を得る。・≪2ドロー≫（自分のデッキからカードを2枚引く）。",
                "【主要】選擇並發揮以下其中1項效果。場上存在我方名稱包含「咆哮獸X5」的數碼寶貝時，則發揮以下所有效果。・此回合內，我方1隻擁有「Xros Heart」特徵的數碼寶貝獲得《安全區攻擊+1》。・《2抽》（從我方的卡組中抽取2張卡片）。",
                "【主要】选择以下的1个效果发动。当我方场上存在名称中包含“高吼兽X5”的数码宝贝时，改为发动以下的所有效果。\n·本回合中，我方1只拥有“Xros Heart”特征的数码宝贝获得《安防攻击+1》效果。\n·《抽2张卡》（从我方的卡组上方抽取2张卡牌）",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XH: CardDef = CardDef {
        number: "T-XH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static X5: CardDef = CardDef {
        number: "T-X5",
        name: "シャウトモンX5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn main_pick_draw_two_without_x5() {
        let reg = Registry::new(vec![&CARD, &XH]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "T-XH"));
        g.players[0].hand = vec!["BT10-095".into()];
        g.players[0].deck = vec!["T-XH".into(); 5];
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // Draw 2
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(before - c.players[0].deck.len(), 2, "drew 2 (mode b)");
    }

    #[test]
    fn main_activates_all_with_x5() {
        let reg = Registry::new(vec![&CARD, &XH, &X5]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "T-X5")); // Shoutmon X5 in play
        g.players[0].battle.push(on_field(2, "T-XH")); // a Xros Heart Digimon to buff
        g.players[0].hand = vec!["BT10-095".into()];
        g.players[0].deck = vec!["T-XH".into(); 5];
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Both T-X5 (iid 1) and the buff target T-XH (iid 2) have the [Xros Heart]
                // trait, so both are offered — pick iid 2 (the one the assertion checks).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // both: drew 2 AND a Xros Heart Digimon has Security Attack
        assert_eq!(before - c.players[0].deck.len(), 2, "drew 2 (all)");
        assert!(
            crate::has_keyword(c, &reg, 2, Property::SecurityAttack(1)),
            "the Xros Heart Digimon gained ＜Security Attack +1＞"
        );
    }

    // [Security]: add this card to its owner's hand (and suppress the §13-1-8-4 trash).
    #[test]
    fn security_adds_to_hand() {
        static ATTACKER95: CardDef = CardDef {
            number: "T-ATK95",
            name: "Atkmon95",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER95]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "T-ATK95"));
        g.players[1].security = vec!["BT10-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT10-095"));
        assert!(!c.players[1].trash.iter().any(|x| x == "BT10-095"));
    }
}
