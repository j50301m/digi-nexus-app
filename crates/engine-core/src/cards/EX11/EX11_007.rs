//! EX11-007 Agumon（アグモン） — Digimon / Red·Green / Lv.3 / DP 1000 / play cost 3 / Rookie / Vaccine /
//!   [Reptile]/[LIBERATOR].
//! Digivolve: Red/Green Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Koromon]: Cost 0 (name-exact, §2-3-1-2).
//! [Effect]
//!   [When Moving] [On Play] 1 of your Digimon with [Tyrannomon] in its name or the [Reptile] or
//!     [Dinosaur] trait gains ＜Raid＞ and ＜Piercing＞ for the turn.
//! [Inherited Effect]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//! (no official Q&A for this card)

use crate::card_query::catalog::ex11_007 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_007::GRANT_PICK;

/// A field Digimon top card with [Tyrannomon] in its name OR the [Reptile]/[Dinosaur] trait.
fn tyranno_or_reptile_dino(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.matches_name(&query::NAME_CONTAINS_TYRANNOMON)
            || (crate::card_query::catalog::ex11_007::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::ex11_007::TRAIT_EXACT_2.matches(&d)))
}

/// `[When Moving]`/`[On Play]`: 1 of your matching Digimon gains ＜Raid＞ + ＜Piercing＞ for the turn.
fn grant_raid_piercing(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| tyranno_or_reptile_dino(&d))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Mandatory "1 of your …": auto-take a lone candidate; a real choice pauses.
    let target = if cands.len() == 1 {
        cands.first().cloned()
    } else {
        ctx.pick_from_iids_prompt(cands, 1, 1, &GRANT_PICK)?
            .first()
            .cloned()
    };
    let Some(iid) = target else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![iid.clone()],
            keyword: Kw::Raid,
            duration: Duration::ThisTurn,
        },
        Op::GrantKeyword {
            targets: vec![iid],
            keyword: Kw::Piercing,
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-007",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24: the printed Red/Green Lv.2 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Koromon]: Cost 0 (name-exact, no colour gate).
        DigivolveReq {
            cost: 0,
            name_exact: Some("コロモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Moving] [On Play]",
            "【移動時】【登場時】",
            "【移動時】【登場時】",
            "【移动时】【登场时】",
        )),
        text: PromptText::new(
            "[When Moving] [On Play] 1 of your Digimon with [Tyrannomon] in its name or the [Reptile] or [Dinosaur] trait gains ＜Raid＞ and ＜Piercing＞ for the turn.",
            "【移動時】【登場時】ターン終了まで、名称に「ティラノモン」を含むか特徴に「爬虫類型」/「恐竜型」を持つ自分のデジモン1体は≪突進≫と≪貫通≫を得る。",
            "【移動時】【登場時】在回合結束前，我方1隻名稱包含「巨龍獸」或擁有「爬蟲類型」/「恐龍型」特徵的數碼寶貝獲得《突進》和《貫通》。",
            "【移动时】【登场时】直到回合结束为止，我方1只名称中包含“巨龙兽”或拥有“爬虫类型”/“恐龙型”特征的数码宝贝获得《突进》和《贯通》效果。",
        ),
    }],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_raid_piercing(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_raid_piercing(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        // Inherited [All Turns]: this Digimon (the top wearing the buried Agumon) gets +1000 DP.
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

    static DINO: CardDef = CardDef {
        number: "T-DINO",
        name: "ダイナモン2",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // Blue Lv.4 — no [Tyrannomon] in the name, neither [Reptile] nor [Dinosaur].
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A Tamer whose `[Main]` moves the FIRST eligible breeding-area Digimon to the battle area —
    // synthesizes `Event::MovedToBattle` (`[When Moving]`) deterministically, without needing to
    // drive the whole turn-opening Breeding phase.
    static MOVER: CardDef = CardDef {
        number: "T-MOVER",
        name: "Movermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveBreedingToBattle {
                            player: ctx.controller,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.attribute.as_trait(), ["ワクチン種"]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"爬虫類型")
        );
        // §4-24 two OR lines + the [Koromon] SDC.
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name_exact == Some("コロモン") && d.cost == 0)
        );
    }

    // [On Play] engine-driven: with 2 candidates (itself, [Reptile], and a [Dinosaur] ally), pick 1
    // to grant ＜Raid＞ + ＜Piercing＞ for the turn.
    #[test]
    fn on_play_engine_grants_raid_piercing_to_dinosaur() {
        let reg = Registry::new(vec![&CARD, &DINO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // above the play cost (3)
        g.next_iid = 40;
        g.players[0].hand = vec!["EX11-007".into()];
        g.players[0].battle.push(inst(2, &["T-DINO"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])], // choose the [Dinosaur] ally over itself
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Raid),
            "the chosen Digimon gained ＜Raid＞ for the turn"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Piercing),
            "the chosen Digimon gained ＜Piercing＞ for the turn"
        );
    }

    // [When Moving] engine-driven: promoting Agumon itself from breeding to battle fires its OWN
    // self-trigger — with no OTHER own Digimon on the field, it is the lone (auto-taken) candidate.
    #[test]
    fn when_moving_engine_grants_raid_piercing_to_self() {
        let reg = Registry::new(vec![&CARD, &MOVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].breeding.push(inst(1, &["EX11-007"]));
        g.players[0].battle.push(inst(2, &["T-MOVER"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0].breeding.is_empty(),
            "Agumon moved out of the breeding area"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Agumon is now on the battle area"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Raid)
                && crate::has_keyword(c, &reg, 1, Property::Piercing),
            "the [When Moving] box auto-granted itself ＜Raid＞ + ＜Piercing＞"
        );
    }

    // The off-trait Digimon is EXCLUDED, not merely un-chosen. Agumon is itself [Reptile], so the
    // pool can never be literally empty on the field — the observable proxy is the SHAPE of the
    // question: with one legal candidate the mandatory "1 of your …" auto-takes and asks nothing.
    // Widen `tyranno_or_reptile_dino` and T-PLAIN joins the pool, turning that silence into a pick.
    #[test]
    fn off_trait_digimon_is_never_a_candidate() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // above the play cost (3)
        g.next_iid = 40;
        g.players[0].hand = vec!["EX11-007".into()];
        g.players[0].battle.push(inst(2, &["T-PLAIN"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[], // Agumon is the lone candidate — a second one would open a pick this script denies
        );
        let c = e.committed();
        let agumon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["EX11-007".to_string()])
            .expect("Agumon entered play")
            .iid;
        assert!(
            crate::has_keyword(c, &reg, agumon, Property::Raid)
                && crate::has_keyword(c, &reg, agumon, Property::Piercing),
            "the lone candidate ([Reptile] Agumon itself) was auto-taken"
        );
        assert!(
            !crate::has_keyword(c, &reg, 2, Property::Raid)
                && !crate::has_keyword(c, &reg, 2, Property::Piercing),
            "and the off-trait Digimon gained neither keyword"
        );
    }

    // Inherited [All Turns]: +1000 DP to the top wearing a buried Agumon.
    #[test]
    fn inherited_plus_1000_dp() {
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // Agumon buried under a Lv.6 top (base DP 11000) → +1000.
        g.players[0].battle.push(inst(1, &["EX11-007", "T-TOP6"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 12000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "inherited +1000 DP"
        );
    }
}
