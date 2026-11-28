//! EX11-008 Elizamon（エリザモン） — Digimon / Red / Lv.3 / DP 1000 / play cost 3 / Rookie / Virus /
//!   [Reptile]/[LIBERATOR].
//! Digivolve: Red Lv.2: Cost 0.
//! [Effect]
//!   [When Moving] [On Play] 1 of your Digimon with the [Reptile] or [Dragonkin] trait gains ＜Raid＞
//!     and +3000 DP for the turn.
//! [Inherited Effect]
//!   [Your Turn] [Once Per Turn] When your opponent's security stack is removed from, gain 1 memory.
//! [Security] (none)
//!
//! References: Q5794.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_008::GRANT_PICK;

/// A field Digimon top card with the [Reptile] or [Dragonkin] trait.
fn reptile_or_dragonkin(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (crate::card_query::catalog::ex11_008::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex11_008::TRAIT_EXACT_2.matches(&d))
}

/// `[When Moving]`/`[On Play]`: 1 of your matching Digimon gains ＜Raid＞ + +3000 DP for the turn.
fn grant_raid_dp(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| reptile_or_dragonkin(&d))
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
        Op::ModifyDp {
            iid,
            delta: 3000,
            duration: Duration::ThisTurn,
        },
    ]))
}

/// Inherited `[Your Turn][Once Per Turn]` (`When::WhenSecurityRemoved`): on your turn, when the
/// OPPONENT's security stack is removed from, gain 1 memory.
fn opp_security_removed_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "YOUR OPPONENT's security stack"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-008",
    name: "エリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your opponent's security stack is removed from, gain 1 memory.",
                "【自分のターン】[ターンに1回]相手のセキュリティが減ったとき、メモリー+1。",
                "【我方回合】［每回合1次］對方安全區卡片減少時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方的安防卡牌减少时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] 1 of your Digimon with the [Reptile] or [Dragonkin] trait gains ＜Raid＞ and +3000 DP for the turn.",
                "【移動時】【登場時】ターン終了まで、特徴に「爬虫類型」/「竜人型」を持つ自分のデジモン1体は≪突進≫を得て、DP+3000。",
                "【移動時】【登場時】在回合結束前，我方1隻擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝獲得《突進》、DP值+3000。",
                "【移动时】【登场时】直到回合结束为止，我方1只拥有“爬虫类型”/“龙人型”特征的数码宝贝获得《突进》效果，且DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_raid_dp(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_raid_dp(ctx),
            },
        ),
        // Inherited [Your Turn][Once Per Turn]: opponent's security removed → gain 1 memory.
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opp_security_removed_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DRAGONKIN: CardDef = CardDef {
        number: "T-DRK",
        name: "Dragmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DRAGONKIN],
        ..CardDef::EMPTY
    };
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

    // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-STM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Tamer whose `[Main]` trashes the top of its OWN controller's security stack — the only way
    // to raise `Event::SecurityRemoved` for a chosen player without an attack, so the two gates of
    // the inherited box (`[Your Turn]` vs "your OPPONENT's security stack") can be probed ONE at a
    // time. Whoever owns it decides which stack shrinks.
    static SELF_SEC_TRASHER: CardDef = CardDef {
        number: "T-SST",
        name: "Selftrashmon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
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

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &DRAGONKIN,
            &PLAIN,
            &TOP6,
            &SEC_TAMER,
            &SELF_SEC_TRASHER,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].deck = vec!["T-PLAIN".into(); 6];
        g.players[1].deck = vec!["T-PLAIN".into(); 6];
        g
    }

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.attribute.as_trait(), ["ウィルス種"]);
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].cost, 0);
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::WhenSecurityRemoved && (e.uses_per_turn == 1))
        );
    }

    // [On Play]: with a [Dragonkin] ally on the board there is a real choice; the chosen one gains
    // ＜Raid＞ and +3000 DP for the turn (the plain Digimon is not even a candidate).
    #[test]
    fn on_play_grants_raid_and_dp() {
        let reg = reg();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DRK"]));
        g.players[0].battle.push(inst(2, &["T-PLAIN"]));
        g.players[0].hand = vec!["EX11-008".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![1])],
        );
        let c = e.committed();
        assert!(crate::has_keyword(c, &reg, 1, Property::Raid));
        assert_eq!(crate::effective_dp(c, &reg, 1), 5000 + 3000);
        assert!(!crate::has_keyword(c, &reg, 2, Property::Raid));
        assert_eq!(c.memory, 5 - 3);
    }

    // Mandatory "1 of your …": a LONE candidate is auto-taken — here Elizamon itself, which carries
    // [Reptile]. No question is raised, so an unscripted pause would fail this test.
    #[test]
    fn on_play_lone_candidate_is_itself_and_auto_taken() {
        let reg = reg();
        let mut g = base_game();
        g.players[0].battle.push(inst(2, &["T-PLAIN"]));
        g.players[0].hand = vec!["EX11-008".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX11-008"))
            .expect("Elizamon is on the field");
        assert!(crate::has_keyword(c, &reg, me.iid, Property::Raid));
        assert_eq!(crate::effective_dp(c, &reg, me.iid), 1000 + 3000);
    }

    // [When Moving]: the §6-4 breeding→battle promotion (NOT a play) runs the same body.
    #[test]
    fn when_moving_from_breeding_grants_raid_and_dp() {
        let reg = reg();
        let mut g = base_game();
        g.phase = Phase::Breeding;
        g.players[0].battle.push(inst(1, &["T-DRK"]));
        g.players[0].breeding.push(inst(7, &["EX11-008"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            // The §6-4 choice with an empty egg deck is [nothing, move]; then the grant pick.
            &[Answer::Number(1), Answer::Iids(vec![1])],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 7) && c.players[0].breeding.is_empty(),
            "the breeding Digimon moved to the battle area"
        );
        assert!(crate::has_keyword(c, &reg, 1, Property::Raid));
        assert_eq!(crate::effective_dp(c, &reg, 1), 5000 + 3000);
    }

    // Inherited [Your Turn][OPT]: on your turn, a card leaving your OPPONENT's security stack gains
    // you 1 memory. Driven by a real attack, whose security check is what removes the card.
    #[test]
    fn inherited_gains_memory_on_opp_security_removed() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX11-008", "T-TOP6"]));
        g.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 1, "one card was checked");
        assert_eq!(c.memory, 3 + 1, "and that gained 1 memory");
    }

    // The two gates of the inherited box, probed ONE AT A TIME. The board that removes an
    // OPPONENT's security card on the OPPONENT's turn isolates `[Your Turn]`; the board that removes
    // YOUR OWN on YOUR turn isolates "your opponent's security stack". (The rewrite left a single
    // negative test that had BOTH conditions false at once, so breaking either gate alone still
    // produced the same "nothing happened" and the test stayed green.)

    // [Your Turn] alone: the OPPONENT's security stack shrinks — the same relation as the positive
    // test — but on the OPPONENT's turn, so nothing is gained.
    #[test]
    fn inherited_inactive_off_turn() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the OPPONENT's turn — the ONLY difference from the positive test
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["EX11-008", "T-TOP6"]));
        g.players[1].battle.push(inst(20, &["T-SST"])); // p1 trashes p1's OWN security top
        g.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 20 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "a card really did leave the opponent's security stack"
        );
        assert_eq!(c.memory, -3, "but off-turn the inherited box gains nothing");
    }

    // "your OPPONENT's security stack" alone: it IS your turn, but the stack that shrinks is YOUR
    // OWN, so nothing is gained.
    #[test]
    fn inherited_no_gain_on_own_security_removed() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 0; // YOUR turn — same as the positive test
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX11-008", "T-TOP6"]));
        g.players[0].battle.push(inst(2, &["T-SST"])); // p0 trashes p0's OWN security top
        g.players[0].security = vec![SecCard::down("T-STM".into()); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "a card really did leave a security stack"
        );
        assert_eq!(
            c.memory, 3,
            "but it was YOUR OWN stack, so the inherited box gains nothing"
        );
    }
}
