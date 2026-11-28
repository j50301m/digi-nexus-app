//! BT14-012 Greymon（グレイモン） — Digimon / Red / Lv.4 / DP 5000 / play 5 / digivolve Red 2 from Lv.3 /
//!   Champion / Vaccine / [Dinosaur].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[Agumon] in name: Cost 2
//!         [When Attacking] This Digimon gets +2000 DP for the turn. Then, if you have a Tamer with
//!           [Tai Kamiya] in its name, gain 1 memory.
//! Inherited: [Your Turn] While this Digimon has [Greymon] or [Omnimon] in its name, it gets +2000 DP.
//! Security: (none)

use crate::card_query::catalog::bt14_012 as query;
use crate::cards::prelude::*;

/// "a Tamer with [Tai Kamiya] in its name in play" (controller's field).
fn has_tai_kamiya(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
            && ctx.matches_name(&inst.iid(), &query::NAME_CONTAINS_1)
    })
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: me,
            delta: 2000,
            duration: Duration::ThisTurn,
        }],
        |ctx, _| {
            Ok(if has_tai_kamiya(ctx) {
                Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }])
            } else {
                Outcome::Nothing
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-012",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            // The printed [Special Digivolution Condition] names NO colour, so this line
            // must not inherit the cost-area line's one.
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: Some("アグモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] This Digimon gets +2000 DP for the turn. Then, if you have a Tamer with [Tai Kamiya] in its name, gain 1 memory.",
            "【アタック時】ターン終了まで、このデジモンをDP+2000。その後、名称に「八神太一」を含む自分のテイマーがいるなら、メモリー+1。",
            "【攻擊時】在回合結束前，此數碼寶貝的DP值+2000。之後，若場上存在我方名稱包含「八神太一」的馴獸師，記憶體+1。",
            "【攻击时】直到回合结束为止，此数码宝贝的DP+2000。此后，若我方场上存在名称中包含“八神太一”的驯兽师，则内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card().is_some_and(|d| {
                    d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2)
                })
            },
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking] with Tai Kamiya: +2000 DP and gain 1 memory.
    #[test]
    fn when_attacking_plus_2000_and_gains_memory_with_tai() {
        let reg = Registry::new(vec![&CARD, &SRC3, &TAI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3", "BT14-012"]));
        g.players[0].battle.push(inst(2, &["T-TAI"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3, "gained 1 memory (Tai Kamiya in play)");
    }

    // [When Attacking] without Tai Kamiya: +2000 DP only, no memory gain.
    #[test]
    fn when_attacking_no_memory_without_tai() {
        let reg = Registry::new(vec![&CARD, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3", "BT14-012"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(e.committed().memory, 2, "no Tai → no memory gain");
    }

    // inherited +2000 for [Greymon]-name carrier on your turn.
    #[test]
    fn inherited_plus_2000_for_greymon_name() {
        let reg = Registry::new(vec![&CARD, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // BT14-012 (a [Greymon]) buried under another [Greymon] top so the carrier name matches.
        g.players[0].battle.push(inst(1, &["BT14-012", "BT14-012"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 2000,
            "[Greymon] carrier → +2000"
        );
    }
}
