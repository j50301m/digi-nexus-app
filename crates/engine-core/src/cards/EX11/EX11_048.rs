//! EX11-048 Ghostmon（ゴースモン） — Digimon / Purple / Lv.3 / DP 1000 / play cost 3 / Rookie / Data /
//!   [Ghost]/[LIBERATOR].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   [When Moving] [On Play] 1 of your Digimon with the [Ghost] trait gains ＜Retaliation＞ until your
//!     opponent's turn ends.
//! [Inherited Effect]
//!   [On Deletion] Gain 1 memory.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_048::GRANT_PICK;

/// A field Digimon top card with the [Ghost] trait.
fn ghost(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::ex11_048::TRAIT_EXACT_1.matches(&d)
}

/// `[When Moving]`/`[On Play]`: 1 of your [Ghost] Digimon gains ＜Retaliation＞ until the opponent's
/// turn ends.
fn grant_retaliation(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| ghost(&d)))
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
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![iid],
        keyword: Kw::Retaliation,
        duration: until_their_turn_end(ctx),
    }]))
}

/// Inherited `[On Deletion]`: when this card is deleted (as a host's leaving digivolution card),
/// gain 1 memory.
fn on_deletion_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-048",
    name: "ゴースモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 1 memory.",
                "【消滅時】メモリー+1。",
                "【消滅時】記憶體+1。",
                "【消灭时】内存值+1。",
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
                "[When Moving] [On Play] 1 of your Digimon with the [Ghost] trait gains ＜Retaliation＞ until your opponent's turn ends.",
                "【移動時】【登場時】相手のターン終了まで、特徴に「ゴースト型」を持つ自分のデジモン1体は≪道連れ≫を得る。",
                "【移動時】【登場時】在對方回合結束前，我方1隻擁有「幽靈型」特徵的數碼寶貝獲得《同行》。",
                "【移动时】【登场时】直到对方的回合结束为止，我方1只拥有“幽灵型”特征的数码宝贝获得《同归于尽》效果。",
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
                run: |ctx| grant_retaliation(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_retaliation(ctx),
            },
        ),
        // Inherited [On Deletion]: gain 1 memory.
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Ghost] Digimon of yours (the ＜Retaliation＞ recipient).
    static GHOST4: CardDef = CardDef {
        number: "T-GH4",
        name: "Ghost4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    // A non-[Ghost] Digimon (never a target).
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // The opposing wall that beats the host in battle.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.attribute.as_trait(), ["データ種"]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"ゴースト型")
        );
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::OnDeletion && e.active_at == ActiveAt::Inherited)
        );
    }

    // [On Play]: the chosen [Ghost] Digimon carries ＜Retaliation＞ on the committed board, and the
    // non-[Ghost] ally is not even offered.
    #[test]
    fn on_play_grants_retaliation_to_a_ghost_only() {
        let reg = Registry::new(vec![&CARD, &GHOST4, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(2, &["T-GH4"]));
        g.players[0].battle.push(inst(3, &["T-PL"]));
        g.players[0].hand = vec!["EX11-048".into()];
        let mut e = Engine::new(g, &reg);
        let mut seen = Vec::new();
        act_scripted_with(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])],
            |d| {
                if let DecisionKind::ChooseDigimon { options, .. } = &d.kind {
                    seen = options.clone();
                }
            },
        );
        // Ghostmon itself has [Ghost], so it and iid 2 are the candidates; the plain ally is not.
        assert!(
            seen.contains(&2),
            "the [Ghost] ally is a candidate: {seen:?}"
        );
        assert!(
            !seen.contains(&3),
            "the non-[Ghost] ally is filtered out: {seen:?}"
        );
        let c = e.committed();
        assert!(crate::has_keyword(c, &reg, 2, Property::Retaliation));
    }

    // [When Moving]: the §6-4 breeding→battle move fires the same body.
    #[test]
    fn when_moving_grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &GHOST4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].deck = vec!["T-GH4".into(); 3];
        g.players[0].breeding.push(inst(7, &["EX11-048"]));
        g.players[0].battle.push(inst(2, &["T-GH4"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            // The breeding mode choice ("nothing"/"move"), then the grant target.
            &[Answer::Number(1), Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 7), "it moved");
        assert!(crate::has_keyword(c, &reg, 2, Property::Retaliation));
    }

    // Inherited [On Deletion]: buried under a host that loses a battle, it gains its owner 1 memory.
    #[test]
    fn inherited_on_deletion_gains_memory() {
        let reg = Registry::new(vec![&CARD, &GHOST4, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        // The host wears Ghostmon as a digivolution card and loses the battle (4000 < 12000).
        g.players[0].battle.push(inst(1, &["EX11-048", "T-GH4"]));
        let mut big = inst(2, &["T-BIG"]);
        big.suspended = true;
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
            &[],
        );
        let c = e.committed();
        assert!(c.players[0].battle.is_empty(), "the host was deleted");
        assert_eq!(c.memory, 3 + 1, "the buried [On Deletion] gained 1 memory");
    }
    #[test]
    fn security_played_ghost_retaliation_ends_this_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::kaiser_game(owner, "EX11-048", "EX10-048");
            game.players[owner].battle[0] =
                witness::instance(1, &["EX11-048", "ST6-08", "EX10-048"]);
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::kaiser_play(&mut engine, &registry),
                StepResult::Idle
            );
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                100,
                Property::Retaliation
            ));
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert!(
                !crate::has_keyword(engine.game(), &registry, 100, Property::Retaliation),
                "current opponent end is the first handover"
            );
        }
    }
    #[test]
    fn own_play_keyword_control_remains_through_the_upcoming_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.memory = if owner == 0 { 10 } else { -10 };
            game.players[owner].hand = vec!["EX11-048".into()];

            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::PlayFromHand {
                        player: owner,
                        idx: 0
                    }
                ),
                StepResult::Idle
            );
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                100,
                Property::Retaliation
            ));
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                100,
                Property::Retaliation
            ));
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert!(!crate::has_keyword(
                engine.game(),
                &registry,
                100,
                Property::Retaliation
            ));
        }
    }
}
