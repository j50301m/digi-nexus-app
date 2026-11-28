//! BT8-103 Lightning Blade（ライトニングブレード） — Green Option, play cost 1.
//! Effect: While you have a Digimon with [Armor Form] in its traits in play, you may use this card
//!         without meeting its color requirements.
//!         [Main] 1 of your Digimon with 2 or more colors gets +2000 DP and ＜Piercing＞ for the turn.
//!         (When this Digimon attacks and deletes an opponent's Digimon and survives the battle, it
//!         performs any security checks it normally would.)
//! Inherited: (none)
//! Security: [Security] Suspend 1 of your opponent's Digimon.
//!
//! Whole-card ownership. Boxes:

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_103::BUFF_PICK;
use crate::decision::prompt::catalog::bt8_103::SEC_SUSPEND_PICK;

/// "a Digimon with [Armor Form] in its traits" — the TRAIT STRING (the §A7 rule-trait view).
fn armor_form(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt8_103::TRAIT_EXACT_1.matches(&d)
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| armor_form(d))
}

fn main_buff_two_color(ctx: &Ctx) -> RunResult {
    // "1 of your Digimon with 2 or more colors" — EFFECTIVE colours ≥ 2.
    let pool: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.game.effective_colors(ctx.registry, iid).len() >= 2)
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(pool, 1, 1, &BUFF_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: target.clone(),
            delta: 2000,
            duration: Duration::ThisTurn,
        },
        Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Piercing,
            duration: Duration::ThisTurn,
        },
    ]))
}

fn security_suspend(ctx: &Ctx) -> RunResult {
    let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-103",
    name: "ライトニングブレード",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(1),
    color_waiver: Some(waiver),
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
                "[Security] Suspend 1 of your opponent's Digimon.",
                "【セキュリティ】相手のデジモン1体をレストさせる。",
                "【安全區】使對方1隻數碼寶貝休息。",
                "【安防】将对方的1只数码宝贝转换为休息状态。",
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
                "[Main] 1 of your Digimon with 2 or more colors gets +2000 DP and ＜Piercing＞ for the turn. (When this Digimon attacks and deletes an opponent's Digimon and survives the battle, it performs any security checks it normally would.)",
                "【メイン】このターンの間、2色以上の自分のデジモン1体をDP+2000し、≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンだけを消滅させたとき、このデジモンはセキュリティをチェックする）を得る。",
                "【主要】此回合內，我方1隻2色以上的數碼寶貝DP值+2000，並獲得《貫通》（此數碼寶貝進行攻擊的對戰階段只消滅對方數碼寶貝時，此數碼寶貝將進行確認安全區）。",
                "【主要】本回合中，我方1只颜色为2种或更多的数码宝贝DP+2000，并获得《贯通》（当此数码宝贝进行攻击的战斗中仅有对方的数码宝贝被消灭时，此数码宝贝将判定安防卡牌）效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_buff_two_color(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GB: CardDef = CardDef {
        number: "T-GB",
        name: "GreenBluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GRN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ARMOR: CardDef = CardDef {
        number: "T-ARM",
        name: "Armormon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Armor,
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: only the 2-colour Digimon is a target; it gains +2000 DP AND ＜Piercing＞ for the turn.
    #[test]
    fn main_buffs_two_color_digimon_dp_and_piercing() {
        let reg = Registry::new(vec![&CARD, &GB, &GRN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-GB")); // 2-colour target
        g.players[0].battle.push(inst(2, "T-GRN")); // mono, not a target
        g.players[0].hand = vec!["BT8-103".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&1) && !options.contains(&2),
                        "only the 2-colour Digimon"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000,
            "5000 + 2000 = 7000 this turn"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "the 2-colour Digimon has ＜Piercing＞ this turn"
        );
    }

    // color_waiver: an [Armor Form] Digimon in play waives the green requirement.
    #[test]
    fn color_waiver_allows_use_without_green() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &ARMOR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-ARM")); // white [Armor Form] — no green
        g.players[0].hand = vec!["BT8-103".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "the [Armor Form] Digimon waives the green colour requirement"
        );
    }

    // [Security]: suspends 1 opponent Digimon.
    #[test]
    fn security_suspends_one_opponent() {
        let reg = Registry::new(vec![&CARD, &GRN, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, "T-GRN")); // p1 attacker
        g.players[0].security = vec!["BT8-103".into()];
        g.players[1].battle.push(inst(10, "T-OPP")); // a p1 Digimon to suspend
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
                .map(|i| i.suspended)
                .unwrap_or(false),
            "[Security] suspended the opponent Digimon"
        );
    }
}
