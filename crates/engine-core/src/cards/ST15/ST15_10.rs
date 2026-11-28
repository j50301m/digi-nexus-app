//! ST15-10 Andromon（アンドロモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Cyborg], Vaccine.
//! Digivolve: black Lv.4 cost 3.
//! Effect: [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash the top card.
//!         You can't trash past level 3 cards.)
//! Inherited: ＜Reboot＞ (This Digimon also unsuspends during your opponent's unsuspend phase.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st15_10::DE_DIGIVOLVE_TARGET;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "1 of your opponent's Digimon" is mandatory; no target ⇒ nothing happens.
    let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DE_DIGIVOLVE_TARGET)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST15-10",
    name: "アンドロモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash the top card. You can't trash past level 3 cards.)",
            "【進化時】相手のデジモン1体を≪退化1≫（重ねられているカードを上から1枚破棄する。Lv.3のカード以降は破棄できない）。",
            "【進化時】將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張重疊的卡片。Lv.3以下的卡片無法廢除）。",
            "【进化时】将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。无法丢弃等级不高于Lv.3的卡牌）。",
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
    persistent: &[Persistent {
        // [Inherited] ＜Reboot＞
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK4: CardDef = CardDef {
        number: "T-BLACK4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.5 host so Andromon can be an UNDER-top (inherited) digivolution card.
    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Top5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_digivolving_de_digivolves_one_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &BLACK4, &OPP3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-BLACK4"])); // Lv.4 black base
        g.players[0].hand = vec!["ST15-10".into()];
        // Sole opponent Digimon (forced target), with a digivolution card under the top.
        g.players[1]
            .battle
            .push(stack_of(10, &["T-OPP3", "T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // ＜De-Digivolve 1＞ the opponent Digimon (forced sole target).
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 2, "cost 3 paid (5 → 2)");
        // The opponent's top card was trashed → it is now its Lv.3 base.
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(opp.stack(), vec!["T-OPP3".to_string()]);
        assert!(c.players[1].trash.iter().any(|x| x == "T-OPP4"));
    }

    #[test]
    fn de_digivolve_stops_at_level_three() {
        // A Lv.3 with no digivolution cards can't be de-digivolved past Lv.3 (§16-12).
        let reg = Registry::new(vec![&CARD, &BLACK4, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-BLACK4"]));
        g.players[0].hand = vec!["ST15-10".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP3"])); // sole, already Lv.3
        let mut e = Engine::new(g, &reg);
        // §16-12 names no eligibility, so the sole Lv.3 sourceless target IS offered
        // and the player names it (marked inert rather than hidden). Naming it changes nothing
        // — the op enforces the floor, and since the filter's copy is gone that is the only
        // place the floor is expressed.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].battle[0].stack(), vec!["T-OPP3".to_string()]); // unchanged
        assert!(c.players[1].trash.is_empty());
    }

    #[test]
    fn inherited_grants_reboot_to_the_top() {
        // [Andromon-inherited, Top5mon-top] ⇒ the active Digimon has ＜Reboot＞.
        let reg = Registry::new(vec![&CARD, &TOP5]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(stack_of(1, &["ST15-10", "T-TOP5"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
    }

    #[test]
    fn reboot_not_granted_without_andromon() {
        // Control: a plain Top5mon (no inherited Andromon) does NOT have ＜Reboot＞.
        let reg = Registry::new(vec![&CARD, &TOP5]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["T-TOP5"]));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Reboot));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
