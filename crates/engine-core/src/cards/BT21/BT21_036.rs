//! BT21-036 Magnamon（マグナモン） — Digimon / Blue·Yellow / Lv.4 / DP 7000 / play 7 / Armor Form / Free /
//!   [Holy Warrior]·[Royal Knight]·[Hero].
//! Digivolve: Blue·Yellow Lv.3: Cost 4 (printed dual-colour → TWO single-colour OR lines, §4-24).
//! Effect: [Special Digivolution Condition] [Digivolve] [Veemon]/Lv.3 w/[Hero] trait: Cost 3
//!         ＜Blocker＞ ＜Armor Purge＞
//!         [When Digivolving] This Digimon unsuspends. Then, to 1 of your opponent's Digimon, give
//!           -2000 DP for the turn for each card with the [Armor Form] trait in your trash.
//! Inherited: (none)
//! Security: (none)
//!
//! - `[Free]` ATTRIBUTE; Form = `Form::Armor`; carries the [Armor Form] trait (BT8/BT9 idiom).
//!
//! - effect `[When Digivolving]`: unsuspend self, then give 1 opponent Digimon −2000 DP for the turn
//!   per [Armor Form] card in YOUR trash. n = 0 (no Armor Form in trash) ⇒ the debuff clause is
//!   skipped (a −0 debuff is meaningless).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_036::DEBUFF_PICK;

/// Count of [Armor Form]-trait cards in the controller's trash.
fn armor_forms_in_trash(ctx: &Ctx) -> usize {
    let p = ctx.controller;
    {
        ctx.game
            .trash(p)
            .iter()
            .filter(|c| {
                ctx.registry.get(c).is_some_and(|d| {
                    crate::card_query::catalog::bt21_036::TRAIT_EXACT_1.matches(&d)
                })
            })
            .count()
    }
}

fn debuff_after_unsuspend(ctx: &Ctx) -> RunResult {
    let n = armor_forms_in_trash(ctx) as i32;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -2000 * n,
        duration: Duration::ThisTurn,
    }]))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: me }],
        |ctx, _| debuff_after_unsuspend(ctx),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-036",
    name: "マグナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Veemon]: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("ブイモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Hero] trait: Cost 3.
        DigivolveReq {
            level: Some(3),
            cost: 3,
            traits: &["ヒーロー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::HERO,
    ],
    properties: &[Property::Blocker, Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] This Digimon unsuspends. Then, to 1 of your opponent's Digimon, give -2000 DP for the turn for each card with the [Armor Form] trait in your trash.",
            "【進化時】このデジモンをアクティブにする。その後、ターン終了まで、相手のデジモン1体を自分のトラッシュの特徴に「アーマー体」を持つカード1枚ごとに、DP-2000。",
            "【進化時】將此數碼寶貝置為活動狀態。之後，在回合結束前，我方廢卡區中每有1張擁有「裝甲體」特徵的卡片，對方1隻數碼寶貝的DP值-2000。",
            "【进化时】将此数码宝贝转换为活跃状态。此后，直到回合结束为止，我方废弃区中每有1张拥有“装甲体”特征的卡牌，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEEMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ARMOR_TRASH: CardDef = CardDef {
        number: "T-ARM",
        name: "Armormon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: unsuspend self + give an opponent Digimon −2000×(Armor Form in trash).
    // 2 Armor Form cards in trash → −4000 DP.
    #[test]
    fn digivolving_unsuspends_and_debuffs_by_armor_count() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &ARMOR_TRASH, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VEE"], true)); // Veemon source, SUSPENDED (unsuspend observable)
        g.players[0].hand = vec!["BT21-036".into()];
        g.players[0].deck = vec!["T-VEE".into(); 3];
        g.players[0].trash = vec!["T-ARM".into(), "T-ARM".into()]; // 2 [Armor Form] → −4000
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Veemon source matches multiple digivolve lines → ChooseMode over distinct costs.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        !e.game().instance(1).expect("source").suspended(),
                        "the Then target is chosen after the unsuspend applied"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "unsuspended self"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000 - 4000,
            "−2000 × 2 Armor Form = −4000"
        );
    }

    // No [Armor Form] in trash → the debuff clause is skipped (no decision), only the unsuspend runs.
    #[test]
    fn no_armor_in_trash_skips_debuff() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VEE"], false));
        g.players[0].hand = vec!["BT21-036".into()];
        g.players[0].deck = vec!["T-VEE".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            5000,
            "no debuff (0 Armor Form in trash)"
        );
    }
}
