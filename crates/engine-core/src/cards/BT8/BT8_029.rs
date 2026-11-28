//! BT8-029 Frozomon（フロゾモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Machine], Virus.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!         the opponent to attack it instead.)
//!         [Your Turn] While your opponent has a Digimon with a digivolution card in play, this
//!         Digimon can't attack.
//! Inherited: [All Turns][Once Per Turn] When a digivolution card of an opponent's Digimon is
//!            trashed, return 1 of your opponent's level 3 Digimon to its owner's hand.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_029::RETURN_PROMPT;

/// Whether `opp` has ANY battle-area Digimon (§4-3-1, incl. a field egg) WITH a digivolution card
/// (§4-3-2, face-down ones included) — "your opponent has a Digimon with a digivolution card in play". Q1719:
/// breeding-area Digimon are NOT counted (only the `battle` zone is read).
fn opponent_has_evolved_digimon(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.battle(opp).any(|inst| {
        digivolution_card_count(pctx.game, inst.iid()) >= 1
            && top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
    })
}

fn inherited_return_lv3(ctx: &Ctx) -> RunResult {
    let Event::DigivolutionCardTrashed { ref hosts } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !hosts
        .iter()
        .any(|(_, facts)| facts.owner == 1 - ctx.controller)
    {
        return Ok(Outcome::Nothing); // "an OPPONENT's Digimon"
    }
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &RETURN_PROMPT,
    )?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::ReturnToHand { iid })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-029",
    name: "フロゾモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MACHINE],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: opponent_has_evolved_digimon,
            grants: &[Modifier::Restrict(Restriction::Attack)],
        },
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns][Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns][Once Per Turn] When a digivolution card of an opponent's Digimon is trashed, return 1 of your opponent's level 3 Digimon to its owner's hand.",
            "【お互いのターン】[ターンに1回]相手のデジモンの進化元が破棄されたとき、Lv.3の相手のデジモン1体を手札に戻す。",
            "【雙方回合】［每回合1次］對方數碼寶貝的進化元遭到廢除時，將對方1隻Lv.3的數碼寶貝放回手牌。",
            "【双方的回合】[每回合1次]当对方数码宝贝的进化源被丢弃时，将对方1只Lv.3的数码宝贝放回到其手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::DigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_return_lv3(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An opponent Digimon WITH a digivolution card (stack height 2).
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "Otopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "Oundmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A bare opponent level-3 (no digivolution card) — does NOT lock Frozomon, IS a bounce target.
    static OPP3_BARE: CardDef = CardDef {
        number: "T-O3",
        name: "Oppthree",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn cant_attack_while_opponent_has_an_evolved_digimon() {
        // On your turn, with an opponent Digimon that has a digivolution card, Frozomon can't attack
        // — the attack is not a legal action.
        let reg = Registry::new(vec![&CARD, &BLUE4, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        let mut froz = stack_of(1, &["T-B4", "BT8-029"]); // Frozomon on top, can normally attack
        froz.entered_turn = 0;
        g.players[0].battle.push(froz);
        g.players[1].battle.push(stack_of(2, &["T-OUND", "T-OTOP"])); // 1 under-card → "evolved"
        crate::persistent_test_support::assert_attack_allowed(&g, &reg, 1, false);
        let actions = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !actions
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 1, .. })),
            "Frozomon can't attack while the opponent has an evolved Digimon"
        );
    }

    #[test]
    fn can_attack_when_opponent_only_has_bare_digimon() {
        // The opponent's only Digimon has NO digivolution card → the lock is off, Frozomon may attack.
        let reg = Registry::new(vec![&CARD, &BLUE4, &OPP3_BARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        let mut froz = stack_of(1, &["T-B4", "BT8-029"]);
        froz.entered_turn = 0;
        g.players[0].battle.push(froz);
        g.players[1].battle.push(stack_of(2, &["T-O3"])); // bare
        crate::persistent_test_support::assert_attack_allowed(&g, &reg, 1, true);
        let actions = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            actions
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 1, .. })),
            "no lock when the opponent has only bare Digimon"
        );
    }

    #[test]
    fn inherited_returns_level3_when_opp_dig_card_trashed() {
        // An effect trashes the bottom digivolution card of the opponent's evolved Digimon; the
        // inherited box returns 1 opponent LEVEL-3 Digimon (the bare one) to the hand.
        fn trash_bottom(_ctx: &Ctx) -> RunResult {
            // Trash the bottom dig card of the opponent's evolved Digimon (iid 3).
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::TrashBottomDigivolution {
                    iid: _ctx.game.test_reference(3),
                    count: Declared::Fixed(1),
                },
            ]))
        }
        static TRASHER: CardDef = CardDef {
            number: "T-TRASH",
            name: "Trashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| trash_bottom(ctx),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD, &BLUE4, &OPP_TOP, &OPP_UNDER, &OPP3_BARE, &TRASHER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 10;
        // Frozomon as an under-card (so the inherited box is live) under a blue Lv.4.
        g.players[0].battle.push(stack_of(1, &["BT8-029", "T-B4"]));
        g.players[0].hand = vec!["T-TRASH".into()]; // 0-cost play that trashes opp's dig card
        g.players[1].battle.push(stack_of(3, &["T-OUND", "T-OTOP"])); // evolved opp (dig card present)
        g.players[1].battle.push(stack_of(4, &["T-O3"])); // a level-3 bounce target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // The play trashes the opp dig card → the inherited box asks for a level-3 to return.
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![4]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 4),
            "level-3 returned to hand"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-O3".to_string())
        );
    }
}
