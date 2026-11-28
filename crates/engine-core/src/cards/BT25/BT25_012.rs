//! BT25-012 Grizzlymon（グリズモン） — Digimon / Red·Green / Lv.4 / DP 6000 / play 5 / Champion / Vaccine /
//!   [Beast]/[Iliad]/[TS].
//! Digivolve: Red Lv.3: Cost 3 / Green Lv.3: Cost 3 (§4-24 dual dump row `colors:["red","green"]`
//!   = TWO single-colour OR lines, never an AND).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your Digimon with [Beast], [Animal] or [Sovereign], other
//!     than [Sea Animal], in any of its traits or the [Shaman] or [TS] trait gains ＜Raid＞ and
//!     +3000 DP for the turn.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//! Q&A: (no official Q&A)
//!
//! Q&A references: Q3377.

use crate::card_query::catalog::bt25_012 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_012::BUFF_PICK;

/// The buff pool: 「特徴に「獣」を含むか特徴「神人型」/「TS」を持つ」.
fn qualifying_traits(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::TRAIT_CONTAINS_BEAST_ANIMAL_SOVEREIGN)
        || d.matches_trait(&query::TRAIT_EXACT_2)
        || d.matches_trait(&query::TRAIT_EXACT_TS)
}

/// `[On Play]/[When Digivolving]`: 1 of your qualifying Digimon gains ＜Raid＞ and +3000 DP for
/// the turn (mandatory when a candidate exists; can target itself).
fn grant_raid_and_dp(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| qualifying_traits(&d))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &BUFF_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Raid,
            duration: Duration::ThisTurn,
        },
        Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-012",
    name: "グリズモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24 dual printed line: two single-colour OR lines (never &[Red, Green]).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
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
            "[On Play] [When Digivolving] 1 of your Digimon with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits or the [Shaman] or [TS] trait gains ＜Raid＞ and +3000 DP for the turn.",
            "【登場時】【進化時】ターン終了まで、特徴に「獣」を含むか特徴「神人型」/「TS」を持つ自分のデジモン1体は≪突進≫を得て、DP+3000。",
            "【登場時】【進化時】在回合結束前，我方1隻含有「獸」特徵或擁有「神人型」/「TS」特徵的數碼寶貝獲得《突進》、DP值+3000。",
            "【登场时】【进化时】直到回合结束为止，我方1只特征中包含“兽”或拥有“神人型”/“TS”特征的数码宝贝获得《突进》效果，且DP+3000。",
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
                run: |ctx| grant_raid_and_dp(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_raid_and_dp(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHAMAN: CardDef = CardDef {
        number: "T-SHA",
        name: "シャーマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SHAMAN],
        ..CardDef::EMPTY
    };
    // A [Sea Animal]-only Digimon — never a buff candidate (exact equality).
    static SEA: CardDef = CardDef {
        number: "T-SEA",
        name: "Seamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g
    }

    // Pool predicate: [Shaman] in, [Beast] in (CARD itself), [Sea Animal]-only out, plain out.
    #[test]
    fn pool_predicate() {
        assert!(qualifying_traits(&crate::LiveCard::loose(&SHAMAN)));
        assert!(
            qualifying_traits(&crate::LiveCard::loose(&CARD)),
            "Grizzlymon is [Beast] — can target itself"
        );
        assert!(
            !qualifying_traits(&crate::LiveCard::loose(&SEA)),
            "[Sea Animal] never satisfies [Beast]/[Animal]"
        );
        assert!(!qualifying_traits(&crate::LiveCard::loose(&PLAIN)));
    }

    // [On Play]: the picked [Shaman] Digimon gains ＜Raid＞ and +3000 DP for the turn; the
    // [Sea Animal] Digimon is never offered.
    #[test]
    fn on_play_buffs_qualifying_digimon() {
        let reg = Registry::new(vec![&CARD, &SHAMAN, &SEA]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SHA"]));
        g.players[0].battle.push(inst(2, &["T-SEA"]));
        g.players[0].hand = vec!["BT25-012".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&1), "[Shaman] offered");
                    assert!(!options.contains(&2), "[Sea Animal] excluded");
                    // The just-played Grizzlymon ([Beast]) is also a legal target.
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Raid),
            "the picked Digimon gained ＜Raid＞ for the turn"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            4000 + 3000,
            "+3000 DP for the turn"
        );
    }

    // Grizzlymon itself qualifies ([Beast]): as the sole candidate the mandatory pick lands on it.
    #[test]
    fn sole_candidate_buffs_itself() {
        let reg = Registry::new(vec![&CARD, &SEA]);
        let mut g = base();
        g.players[1].battle.push(inst(9, &["T-SEA"]));
        g.players[0].hand = vec!["BT25-012".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&9),
                        "the opponent's Digimon is never a target"
                    );
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT25-012"))
            .expect("on field");
        assert!(
            crate::has_keyword(c, &reg, me.iid, Property::Raid),
            "Grizzlymon buffed itself (mandatory, sole candidate)"
        );
        assert_eq!(crate::effective_dp(c, &reg, me.iid), 6000 + 3000);
    }

    // [When Digivolving] (effect index 1): digivolving into Grizzlymon buffs a qualifying Digimon.
    #[test]
    fn when_digivolving_buffs_qualifying_digimon() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &SHAMAN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PLAIN"])); // digivolve source (Red Lv.3)
        g.players[0].battle.push(inst(2, &["T-SHA"])); // buff target ([Shaman])
        g.players[0].hand = vec!["BT25-012".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Raid),
            "the picked Digimon gained ＜Raid＞ for the turn"
        );
        assert_eq!(crate::effective_dp(c, &reg, 2), 4000 + 3000);
    }

    // Static shape: OR-split lines + the cheaper [TS] special line + inherited [All Turns] DP.
    #[test]
    fn static_shape_and_inherited_dp() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(3) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(3) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(3) && r.cost == 2)
        );

        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-012", "T-PLAIN"])); // Grizzlymon buried
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 1000,
            "[All Turns] +1000"
        );
        g.turn = 1;
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000 + 1000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000 + 1000, "both turns");
    }
}
