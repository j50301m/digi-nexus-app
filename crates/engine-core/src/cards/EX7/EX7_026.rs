//! EX7-026 Starmon（スターモン） — Yellow Digimon, Lv.4, DP 4000, play cost 4, Champion, Data, [Mutant][NSp].
//! Digivolve: Yellow Lv.3: Cost 2.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[NSp] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn.
//! [Inherited] ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!   card, it isn't deleted.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_026::DEBUFF;

/// `[On Play]`/`[When Digivolving]`: 1 opponent Digimon -3000 DP for the turn.
fn debuff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-026",
    name: "スターモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // Printed same-colour cost-area line: Yellow Lv.3, cost 2.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[NSp] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT, crate::TypeTrait::NSP],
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
            "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn.",
            "【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-3000。",
            "【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-3000。",
            "【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-3000。",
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
                run: |ctx| debuff(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff(ctx),
            },
        ),
    ],
    // [Inherited] ＜Barrier＞ — a role-scoped persistent grant (printed-icon idiom, BT13-043).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [NSp] Lv.3 base — the special-dv-condition source.
    static NSP3: CardDef = CardDef {
        number: "T-NSP3",
        name: "Nsp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green], // OFF-colour: only the [NSp] special line can carry this digivolve
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: 1 opponent Digimon -3000 DP for the turn.
    #[test]
    fn on_play_debuffs_one_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8; // above the play cost of 4
        g.next_iid = 10;
        g.players[1].battle.push(inst(2, &["T-FOE"]));
        g.players[0].hand = vec!["EX7-026".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            1000,
            "4000 − 3000 for the turn"
        );
    }

    // [When Digivolving] (the second box, same body) on the [NSp] special-dv line: an OFF-colour
    // (green) [NSp] Lv.3 digivolves into Starmon and the debuff still fires.
    #[test]
    fn nsp_special_digivolve_line_accepts_off_colour_nsp_source() {
        let reg = Registry::new(vec![&CARD, &NSP3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-NSP3"])];
        g.players[1].battle.push(inst(2, &["T-FOE"]));
        g.players[0].hand = vec!["EX7-026".into()];
        g.players[0].deck = vec!["T-NSP3".into()]; // §8-1-3 bonus draw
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
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("EX7-026"),
            "the off-colour [NSp] Lv.3 digivolved into Starmon via the special-dv line"
        );
        assert_eq!(c.memory, 8, "the [NSp] line cost 2 (10 → 8)");
        assert_eq!(crate::effective_dp(c, &reg, 2), 1000);
    }

    // [Inherited] ＜Barrier＞: live on the carrier while Starmon is a digivolution card.
    #[test]
    fn inherited_grants_barrier_to_the_carrier() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX7-026", "T-FOE"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
