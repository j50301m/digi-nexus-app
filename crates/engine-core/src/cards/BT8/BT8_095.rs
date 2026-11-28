//! BT8-095 Fire Rocket（ファイアロケット） — Red Option, play cost 1.
//! Effect: While you have a Digimon with [Armor Form] in its traits in play, you may use this card
//!         without meeting its color requirements.
//!         [Main] 1 of your Digimon with 2 or more colors gains ＜Security Attack +1＞ for the turn.
//!         (This Digimon checks 1 additional security card.)
//! Inherited: (none)
//! Security: [Security] Delete 1 of your opponent's Digimon with ＜Blocker＞.
//!
//! Whole-card ownership. Boxes:
//!
//! References: Q4705.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_095::GRANT_PICK;
use crate::decision::prompt::catalog::bt8_095::SEC_DELETE_PICK;

/// "a Digimon with [Armor Form] in its traits" — the TRAIT STRING (the §A7 rule-trait view).
fn armor_form(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt8_095::TRAIT_EXACT_1.matches(&d)
}

/// `color_waiver`: while you have an [Armor Form]-trait Digimon in play, the colour requirement is
/// waived. The card is in hand, so this reads the controller's battle area (`controls_field_digimon`).
fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| armor_form(d))
}

fn main_grant_sec_attack(ctx: &Ctx) -> RunResult {
    // "1 of your Digimon with 2 or more colors" — EFFECTIVE colours ≥ 2 (printed ∪ also-treated-as).
    let pool: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.game.effective_colors(ctx.registry, iid).len() >= 2)
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(pool, 1, 1, &GRANT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

fn security_delete_blocker(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().has_keyword(Property::Blocker),
        false,
        &SEC_DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-095",
    name: "ファイアロケット",
    card_type: CardType::Option,
    colors: &[Color::Red],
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
                "[Security] Delete 1 of your opponent's Digimon with ＜Blocker＞.",
                "【セキュリティ】≪ブロッカー≫を持つ相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻持有《格擋》的數碼寶貝。",
                "【安防】消灭对方1只拥有《阻挡者》效果的数码宝贝。",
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
                "[Main] 1 of your Digimon with 2 or more colors gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
                "【メイン】このターンの間、2色以上の自分のデジモン1体は≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【主要】此回合內，我方1隻2色以上的數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【主要】本回合中，我方1只颜色为2种或更多的数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant_sec_attack(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_delete_blocker(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 2-colour (red/blue) Digimon — the [Main] target.
    static RB: CardDef = CardDef {
        number: "T-RB",
        name: "RedBluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A mono Digimon (NOT a [Main] target).
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [Armor Form]-trait Digimon (white) — the colour-waiver condition.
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
    // An opponent Digimon WITH printed ＜Blocker＞ (a [Security] delete target).
    static BLK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    // An opponent Digimon WITHOUT ＜Blocker＞.
    static NOBLK: CardDef = CardDef {
        number: "T-NOB",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: only the 2-colour Digimon is a target; it gains ＜Security Attack +1＞ for the turn.
    #[test]
    fn main_grants_security_attack_to_two_color_digimon() {
        let reg = Registry::new(vec![&CARD, &RB, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-RB")); // 2-colour target (also waives nothing — red card present)
        g.players[0].battle.push(inst(2, "T-RED")); // mono, not a target
        g.players[0].hand = vec!["BT8-095".into()];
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
        // The granted ＜Security Attack +1＞ reads through `has_keyword`.
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "the 2-colour Digimon has ＜Security Attack +1＞ this turn"
        );
    }

    // color_waiver: with an [Armor Form]-trait Digimon in play (and NO red card), the red Option is
    // still legal to use.
    #[test]
    fn color_waiver_allows_use_without_red() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &ARMOR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-ARM")); // white [Armor Form] — no red anywhere
        g.players[0].hand = vec!["BT8-095".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "the [Armor Form] Digimon waives the red colour requirement"
        );
    }

    // Without an [Armor Form] Digimon (and no red), the waiver does NOT apply.
    #[test]
    fn no_armor_no_red_cannot_use() {
        use crate::legal_actions;
        // A plain white Digimon (NOT [Armor Form]).
        static WHITE: CardDef = CardDef {
            number: "T-WHT",
            name: "Whitemon",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &WHITE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-WHT"));
        g.players[0].hand = vec!["BT8-095".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "no [Armor Form] Digimon and no red card → can't use the red Option"
        );
    }

    // [Security]: deletes 1 opponent Digimon with ＜Blocker＞ — a non-Blocker is NOT a target.
    #[test]
    fn security_deletes_blocker_only() {
        let reg = Registry::new(vec![&CARD, &RED, &BLK, &NOBLK]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, "T-RED")); // p1 attacker
        g.players[0].security = vec!["BT8-095".into()];
        g.players[1].battle.push(inst(10, "T-BLK")); // a ＜Blocker＞ → eligible
        g.players[1].battle.push(inst(11, "T-NOB")); // no ＜Blocker＞ → not eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(!options.contains(&11), "only the ＜Blocker＞ is a target");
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ＜Blocker＞ was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the non-Blocker survived"
        );
    }
}
