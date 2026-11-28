//! EX4-027 GoldVeedramon（ゴールドブイドラモン） — Digimon / Yellow·Blue / Lv.4 / DP 6000 / play cost 6 / Armor Form /
//!   Vaccine / [Mythical Dragon]. Digivolve: Yellow 3 from Lv.3.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 2 from [Veemon]
//!   ＜Armor Purge＞ (When this Digimon would be deleted, you may trash the top card of this Digimon
//!     to prevent that deletion.)
//!   [When Digivolving] 1 of your opponent's Digimon gets -2000 DP for the turn. If you have a blue
//!     or yellow Tamer in play, or if you have a card with the [Armor Form] trait in your trash, 1 of
//!     your opponent's Digimon with 6000 DP or less can't attack or block until the end of your
//!     opponent's turn.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3469 — a Digimon targeted by "can't attack or block" stays affected until the timing even if
//!   its DP later rises to 7000+ (a snapshot on the chosen iid). Q3470 — the -2000 applies FIRST, so a
//!   Digimon reduced to exactly 6000 CAN be chosen for the "6000 DP or less" restriction clause (this
//!   run projects that -2000 onto the reduced target when building the ≤6000 candidate list).
//!
//! - digivolve: printed Yellow Lv.3 (mono-colour → one line). Plus special "2 from [Veemon]" →
//!   a bare-name exact line cost 2.
//!
//! References: §16-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_027::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex4_027::RESTRICT_PICK;

/// A card treated as having the [Armor Form] trait.
///
/// §2-3-2: the form cell IS a trait, so `base_traits` answers this — and it also picks up a
/// §2-3-4-2 `(Rule) Trait: Has [X]` grant, which the raw `form ==` compare silently misses.
/// This used to be `d.form == Form::Armor || base_traits(…)` — the same OR the attribute half
/// carried in 60 places before §2-3-2 moved into `base_traits`.
fn is_armor_form(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex4_027::TRAIT_EXACT_1.matches(&d)
}

/// "a blue or yellow Tamer in play" (controller side) OR "a card with the [Armor Form] trait in your
/// trash".
fn restriction_condition(ctx: &Ctx) -> bool {
    let tamer_in_play = ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
            d.is_tamer() && (d.has_color(Color::Blue) || d.has_color(Color::Yellow))
        })
    });
    let armor_in_trash = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .any(|c| ctx.registry.get(c).is_some_and(is_armor_form));
    tamer_in_play || armor_in_trash
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // (1) 1 opponent Digimon gets -2000 DP (mandatory when a target exists).
    let debuff_target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?;
    if let Some(iid) = debuff_target {
        ops.push(Op::ModifyDp {
            iid,
            delta: -2000,
            duration: Duration::ThisTurn,
        });
    }
    // (2) conditional "can't attack or block" — Q3470: the ≤6000 test reads the DP the -2000 really
    // left. That read happens in the continuation, on the live board. Subtracting 2000
    // from the pre-op snapshot assumed the reduction landed; a Digimon carrying
    // `Immunity::DpReduction` (BT3-105) keeps its 8000 and must NOT be a "6000 DP or less" candidate.
    if ops.is_empty() {
        return restrict_le_6000(ctx); // no reduction to apply — an empty step 1 is just step 2
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        restrict_le_6000(ctx)
    }))
}

/// "If you have a blue or yellow Tamer in play, or if you have a card with the [Armor Form] trait in
/// your trash, 1 of your opponent's Digimon with 6000 DP or less can't attack or block until the end
/// of your opponent's turn" — a snapshot on the chosen iid (Q3469), taken over the post-reduction DP.
fn restrict_le_6000(ctx: &Ctx) -> RunResult {
    if !restriction_condition(ctx) {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| ctx.dp(iid) <= 6000)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &RESTRICT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: iid.clone(),
            restriction: Restriction::Attack,
            duration: dur.clone(),
        },
        Op::Restrict {
            iid,
            restriction: Restriction::Block,
            duration: dur,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-027",
    name: "ゴールドブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ブイモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MYTHICAL_DRAGON],
    properties: &[Property::ArmorPurge],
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
            "[When Digivolving] 1 of your opponent's Digimon gets -2000 DP for the turn. If you have a blue or yellow Tamer in play, or if you have a card with the [Armor Form] trait in your trash, 1 of your opponent's Digimon with 6000 DP or less can't attack or block until the end of your opponent's turn.",
            "【進化時】このターンの間、相手のデジモン1体をDP-2000。青か黄の自分のテイマーがいるか、自分のトラッシュに特徴に「アーマー体」を持つカードがあるなら、次の相手のターン終了まで、DP6000以下の相手のデジモン1体はアタックとブロックができない。",
            "【進化時】此回合內，對方1隻數碼寶貝的DP值-2000。若場上存在我方藍色或黃色馴獸師，或在我方廢卡區中有擁有「裝甲體」特徵的卡片，在下一個對方回合結束前，對方1隻DP值6000以下的數碼寶貝無法攻擊。",
            "【进化时】本回合中，对方1只数码宝贝的DP-2000。若我方场上存在蓝色或黄色驯兽师，或我方废弃区中存在拥有“装甲体”特征的卡牌，则直到下个对方的回合结束为止，对方1只DP不高于6000的数码宝贝无法进行攻击和阻挡。",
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
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Blue Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    };
    static OPP8: CardDef = CardDef {
        number: "T-OPP8",
        name: "Eightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // An 8000 DP opponent Digimon that can't have its DP reduced (BT3-105's ＜Breath of the Gods＞
    // family) — the -2000 is short-circuited, so it never becomes a "6000 DP or less" candidate.
    static OPP8_NO_REDUCE: CardDef = CardDef {
        number: "T-OPP8N",
        name: "Steadymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_pctx| {
                vec![Modifier::Immune(Immunity::DpReduction)]
            }),
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_armor_purge() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX4-027"]));
        let e = Engine::new(g, &reg);
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::ArmorPurge
        ));
    }

    // Blocked step 1: the -2000 is short-circuited by `Immunity::DpReduction`, so the
    // target is still at 8000 when clause (2) looks for a "6000 DP or less" Digimon — there is no
    // candidate and nothing is restricted. Q3470 says the reduction applies FIRST, not that it
    // always lands; the old code subtracted 2000 from the snapshot and offered an 8000 DP target.
    #[test]
    fn a_blocked_reduction_makes_no_six_thousand_candidate() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &TAMER, &OPP8_NO_REDUCE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VEE"]));
        g.players[0].battle.push(inst(2, &["T-TM"]));
        g.players[0].hand = vec!["EX4-027".into()];
        g.players[0].deck = vec!["T-VEE".into()];
        g.players[1].battle.push(inst(3, &["T-OPP8N"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 3),
            8000,
            "the DP reduction was blocked, so the target is still at 8000"
        );
        let mods = crate::collect_modifiers(c, &reg, 3);
        assert!(
            !mods.contains(&Modifier::Restrict(Restriction::Attack))
                && !mods.contains(&Modifier::Restrict(Restriction::Block)),
            "an 8000 DP Digimon is not a \"6000 DP or less\" target, got {mods:?}"
        );
    }

    // [When Digivolving]: -2000 to the 8000-DP opponent → 6000, and (with a blue Tamer in play) that
    // same Digimon can then be chosen for the ≤6000 "can't attack or block" clause (Q3470).
    #[test]
    fn digivolve_debuffs_then_restricts_reduced_target() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &TAMER, &OPP8]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VEE"])); // source (→ GoldVeedramon)
        g.players[0].battle.push(inst(2, &["T-TM"])); // blue Tamer (the condition)
        g.players[0].hand = vec!["EX4-027".into()];
        g.players[0].deck = vec!["T-VEE".into()];
        g.players[1].battle.push(inst(3, &["T-OPP8"])); // 8000 → 6000 after -2000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 3), 6000, "8000 − 2000 = 6000");
        let mods = crate::collect_modifiers(c, &reg, 3);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can't attack (Q3470)"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "can't block"
        );
    }

    // Without the condition (no blue/yellow Tamer, no [Armor Form] in trash): only the -2000 applies.
    #[test]
    fn digivolve_no_restriction_without_condition() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &OPP8]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VEE"]));
        g.players[0].hand = vec!["EX4-027".into()];
        g.players[0].deck = vec!["T-VEE".into()];
        g.players[1].battle.push(inst(3, &["T-OPP8"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 3), 6000, "still -2000");
        assert!(
            !crate::collect_modifiers(c, &reg, 3)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "no restriction without the condition"
        );
    }

    // Regression: "a blue or yellow Tamer in play" is the Tamer's CURRENT colour. A
    // printed-red Tamer an effect made blue (§2-2 gained colour, Q1728) IS a blue Tamer — the
    // restriction clause fires. (The printed read answered "red" and applied only the -2000.)
    #[test]
    fn a_tamer_that_is_blue_only_by_effect_opens_the_restriction() {
        static RED_TAMER: CardDef = CardDef {
            number: "T-RTM",
            name: "Red Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VEEMON, &RED_TAMER, &OPP8]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VEE"]));
        let mut tamer = inst(2, &["T-RTM"]); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["EX4-027".into()];
        g.players[0].deck = vec!["T-VEE".into()];
        g.players[1].battle.push(inst(3, &["T-OPP8"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 3)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the Tamer is blue NOW ⇒ the condition holds ⇒ can't attack"
        );
    }
}
