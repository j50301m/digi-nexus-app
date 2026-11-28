//! ST10-05 Angewomon（エンジェウーモン） — Yellow Digimon, Lv.5, DP 6000, play cost 6, Ultimate, [Archangel],
//! Vaccine.
//! Digivolve: 3 from a Lv.4 Yellow OR Purple.
//! Effect: [On Play] 1 of your opponent's Digimon gains ＜Security Attack -2＞ until the end of
//!         your opponent's next turn. (This Digimon checks 2 fewer security cards.)
//! Inherited: [Your Turn] While you have a purple Digimon in play, this Digimon gains
//!            ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st10_05::GRANT_SEC_MINUS2;

fn on_play_sec_minus2(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_SEC_MINUS2)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(-2),
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

fn inherited_sec_plus1_condition(pctx: &PersistentCtx) -> bool {
    if !pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid())
            .is_some_and(|d| d.is_digimon() && d.has_color(Color::Purple))
    }) {
        return false;
    }
    true
}

pub static CARD: CardDef = CardDef {
    number: "ST10-05",
    name: "エンジェウーモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        },
        DigivolveReq {
            colors: &[Color::Purple],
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
        },
    ],
    traits: &[crate::TypeTrait::ARCHANGEL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] 1 of your opponent's Digimon gains ＜Security Attack -2＞ until the end of your opponent's next turn. (This Digimon checks 2 fewer security cards.)",
            "【登場時】次の相手のターン終了時まで、相手のデジモン1体に≪セキュリティアタック-2≫（このデジモンがチェックするセキュリティの枚数-2）を与える。",
            "【登場時】在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-2》（此數碼寶貝進行確認安全區的張數-2）。",
            "【登场时】直到下个对方的回合结束时为止，给与对方的1只数码宝贝《安防攻击-2》（此数码宝贝判定安防卡牌的张数-2）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_sec_minus2(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_sec_plus1_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A yellow carrier with Angewomon as an inherited card (for the [Your Turn] Sec +1 test).
    static CARRIER: CardDef = CardDef {
        number: "T-CARRIER",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static PURPLE: CardDef = CardDef {
        number: "T-PURPLE",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &Y4, &OPP, &CARRIER, &PURPLE])
    }

    #[test]
    fn on_play_grants_security_attack_minus2_to_an_opponent() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].hand = vec!["ST10-05".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP"])); // sole opponent ⇒ forced target
        let mut e = Engine::new(g, &reg);
        // Sole opponent Digimon ⇒ confirmed via a forced single-option prompt.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        // The opponent now carries the granted ＜Security Attack -2＞.
        assert!(has_keyword(c, &reg, 10, Property::SecurityAttack(-2)));
    }

    #[test]
    fn inherited_grants_security_attack_plus1_with_a_purple() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]: the carrier's controller is the turn player
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Angewomon as an inherited card under a yellow carrier (iid 1).
        g.players[0]
            .battle
            .push(stack_of(1, &["ST10-05", "T-CARRIER"]));
        g.players[0].battle.push(stack_of(2, &["T-PURPLE"])); // the required purple Digimon
        let g2 = g.clone();
        let e = Engine::new(g, &reg);
        // With a purple Digimon in play, the carrier gains ＜Security Attack +1＞.
        assert!(has_keyword(
            e.committed(),
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
        // Remove the purple Digimon ⇒ no grant.
        let mut g3 = g2;
        g3.players[0].battle.pop(); // drop the purple Digimon
        let e2 = Engine::new(g3, &reg);
        assert!(!has_keyword(
            e2.committed(),
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }

    // Regression: "a purple Digimon in play" is the Digimon's CURRENT colour. A
    // printed-yellow Digimon an effect made purple (§2-2 gained colour, Q1728) IS purple → the
    // carrier gains ＜Security Attack +1＞. (The printed read answered "yellow" and withheld it.)
    #[test]
    fn inherited_grants_with_a_digimon_that_is_purple_only_by_effect() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST10-05", "T-CARRIER"]));
        let mut ally = stack_of(2, &["T-Y4"]); // printed YELLOW
        ally.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Purple),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(ally);
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }
}
