//! BT22-048 Togemon（トゲモン） — Digimon / Green·Red / Lv.4 / DP 5000 / play 5 / Champion / Data /
//!   [Vegetation][CS].
//! Digivolve: Green·Red Lv.3: Cost 3 (two single-colour OR lines, §4-24). [Special Digivolution
//!   Condition] [Digivolve] Lv.3 w/[CS] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your Digimon gets +3000 DP for the turn. Then, if this
//!     Digimon's stack has 2 or more same-level cards, this Digimon gains ＜Raid＞ and ＜Piercing＞ for
//!     the turn.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A: Q4901 "2 or more same-level cards" = 2+ stacked cards sharing a level (top + digivolution
//!   cards, §counted together).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_048::BUFF_PICK;

/// Q4901: does this instance's stack contain 2+ cards that share a level (top + digivolution cards)?
fn stack_has_two_same_level(ctx: &Ctx, iid: Iid) -> bool {
    stack_has_same_level_pair(ctx.game, ctx.registry, iid)
}

/// `[On Play]/[When Digivolving]`: +3000 DP to 1 of your Digimon; then (if 2+ same-level stack cards)
/// this Digimon gains ＜Raid＞ + ＜Piercing＞ for the turn.
fn on_play(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)? {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        grant_raid_piercing(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            grant_raid_piercing(ctx)
        }))
    }
}

fn grant_raid_piercing(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(me) = ctx.self_iid.clone()
        && stack_has_two_same_level(ctx, me.clone())
    {
        ops.push(Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Raid,
            duration: Duration::ThisTurn,
        });
        ops.push(Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Piercing,
            duration: Duration::ThisTurn,
        });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-048",
    name: "トゲモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::CS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] 1 of your Digimon gets +3000 DP for the turn. Then, if this Digimon's stack has 2 or more same-level cards, this Digimon gains ＜Raid＞ and ＜Piercing＞ for the turn.",
            "【登場時】【進化時】ターン終了まで、自分のデジモン1体をDP+3000。その後、このデジモンにLv.の同じカードが2枚以上重ねられているなら、ターン終了まで、このデジモンは≪突進≫と≪貫通≫を得る。",
            "【登場時】【進化時】在回合結束前，我方1隻數碼寶貝的DP值+3000。之後，若疊放在此數碼寶貝、相同Lv.的卡片有2張以上，在回合結束前，此數碼寶貝獲得《突進》和《貫通》。",
            "【登场时】【进化时】直到回合结束为止，我方1只数码宝贝的DP+3000。此后，若此数码宝贝中重叠有2张或更多Lv.数值相同的卡牌，则直到回合结束为止，此数码宝贝获得《突进》和《贯通》效果。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain green Lv.3 source: it matches ONLY Togemon's green Lv.3 digivolve line. A green [CS]
    // source would ALSO match the Lv.3-w/[CS] line, making the engine raise a `ChooseMode` (which
    // cost line) that this test's driver doesn't answer.
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Source3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BURIED4: CardDef = CardDef {
        number: "T-B4",
        name: "Buried4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolve Togemon (Lv.4) onto a Lv.3 source with a Lv.4 dvc → same-level
    // pair → +3000 DP to a Digimon AND Togemon gains ＜Raid＞ + ＜Piercing＞.
    #[test]
    fn buff_then_raid_piercing_on_pair() {
        let reg = Registry::new(vec![&CARD, &SRC3, &BURIED4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B4", "T-SRC3"])); // Lv.4 dvc + Lv.3 source top
        g.players[0].hand = vec!["BT22-048".into()];
        g.players[0].deck = vec!["T-SRC3".into(); 3];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000 + 3000,
            "+3000 DP for the turn"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Raid),
            "gained ＜Raid＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "gained ＜Piercing＞"
        );
    }

    // [On Play] (effect index 0): playing Togemon gives +3000 DP to a Digimon (no same-level pair
    // on a bare stack → no ＜Raid＞/＜Piercing＞ clause).
    #[test]
    fn on_play_buffs_a_digimon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-048".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![40])],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 40), 5000 + 3000);
    }

    #[test]
    fn inherited_your_turn_plus_2000() {
        let reg = Registry::new(vec![&CARD, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-048", "T-SRC3"])); // Togemon buried, YOUR turn
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000 + 2000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000 + 2000);
        // Opponent's turn → no bonus.
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000);
    }
}
