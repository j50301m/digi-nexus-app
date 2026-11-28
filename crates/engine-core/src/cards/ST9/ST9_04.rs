//! ST9-04 ExVeemon（エクスブイモン） — Blue Digimon, Lv.4, DP 4000, play cost 4, Champion, [Mythical Dragon],
//! Free.
//! Digivolve: cost 2 from a Lv.3 Blue or Green.
//! Effect: When you would play this card from your hand, if you have a green Digimon in play,
//!         reduce its play cost by 1.
//! Inherited: [When Attacking] If you have a green Digimon in play, this Digimon gets +1000 DP
//!            for the turn.
//! Security: (none)

use crate::cards::prelude::*;

fn has_green_digimon(ctx: &PersistentCtx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_digimon() && d.has_color(Color::Green))
    })
}

// A §7-1-3: -1 play cost while the controller has a green Digimon in play (else 0).
fn green_play_discount(ctx: &PersistentCtx) -> i32 {
    if has_green_digimon(ctx) { 1 } else { 0 }
}

fn inherited_attack_plus_1000(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx
        .all_digimons(Filter::your_digimon().color(Color::Green))
        .is_empty()
    {
        Ok(Outcome::Nothing)
    } else {
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: me,
            delta: 1000,
            duration: Duration::ThisTurn,
        }]))
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST9-04",
    name: "エクスブイモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::MYTHICAL_DRAGON],
    play_cost_mods: &[PlayCostMod {
        reduction: green_play_discount,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If you have a green Digimon in play, this Digimon gets +1000 DP for the turn.",
            "【アタック時】緑の自分のデジモンがいるとき、このターンの間、このデジモンのDPを+1000する。",
            "【攻擊時】場上存在我方綠色數碼寶貝時，在這個回合，此數碼寶貝的DP值+1000。",
            "【攻击时】当我方的场上存在绿色数码宝贝时，本回合中，此数码宝贝的DP+1000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_attack_plus_1000(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Memory spent (p0 side, positive = p0) after playing ExVeemon with/without a green in play.
    fn memory_after_play(with_green: bool) -> i32 {
        let reg = Registry::new(vec![&CARD, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        if with_green {
            g.players[0].battle.push(stack_of(1, &["T-GRN"]));
        }
        g.players[0].hand = vec!["ST9-04".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        e.committed().memory
    }

    #[test]
    fn play_cost_reduced_by_1_with_a_green() {
        // base cost 4 → 3 with a green; paying 3 from 10 leaves 7.
        assert_eq!(memory_after_play(true), 7);
    }

    // Regression: "a green Digimon in play" is the Digimon's CURRENT colour. A
    // printed-blue Digimon an effect made green (§2-2 gained colour, Q1728) IS green — the −1
    // applies. (The printed read answered "blue" and charged the full 4.)
    #[test]
    fn play_cost_reduced_by_a_digimon_that_is_green_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        let mut ally = stack_of(1, &["T-TOP"]); // printed BLUE
        ally.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(ally);
        g.players[0].hand = vec!["ST9-04".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(
            e.committed().memory,
            7,
            "the ally is green NOW ⇒ cost 4 → 3, 10 − 3 = 7"
        );
    }

    #[test]
    fn full_cost_without_a_green() {
        // base cost 4; paying 4 from 10 leaves 6.
        assert_eq!(memory_after_play(false), 6);
    }

    fn attack_dp(with_green: bool) -> i32 {
        let reg = Registry::new(vec![&CARD, &GREEN, &TOP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST9-04", "T-TOP"])); // ExVeemon under attacker
        if with_green {
            g.players[0].battle.push(stack_of(2, &["T-GRN"]));
        }
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        // read the attacker's effective DP right after the attack (buff is ThisTurn).
        crate::effective_dp(e.committed(), &reg, 1)
    }

    #[test]
    fn inherited_plus_1000_when_attacking_with_a_green() {
        assert_eq!(attack_dp(true), 7000); // 6000 host + 1000
    }

    #[test]
    fn inherited_no_bonus_without_a_green() {
        assert_eq!(attack_dp(false), 6000);
    }
}
