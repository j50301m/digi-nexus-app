//! BT3-014 Silphymon（シルフィーモン） — Red Digimon, Lv.5, DP 7000, play cost 7, [Beastkin], Free.
//! Digivolve: Red Lv.4: Cost 3 / Yellow Lv.4: Cost 3 (a two-colour source line → two alternatives).
//! Effect: [When Digivolving] Change the original DP of 1 of your opponent's level 4 or lower
//!         Digimon to 1000 for the turn.
//!         [Your Turn] This Digimon is also treated as yellow.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_014::DP_TARGET;

fn when_digivolving_set_base_dp(ctx: &Ctx) -> RunResult {
    let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DP_TARGET)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::SetBaseDp {
        iid,
        value: 1000,
        duration: Duration::ThisTurn,
    }]))
}
pub static CARD: CardDef = CardDef {
    number: "BT3-014",
    name: "シルフィーモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Free,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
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
            "[When Digivolving] Change the original DP of 1 of your opponent's level 4 or lower Digimon to 1000 for the turn.",
            "【進化時】このターンの間、Lv.4以下の相手のデジモン1体の元々のDPを1000に変更する。",
            "【進化時】此回合內，將對方1隻Lv.4以下數碼寶貝的DP值變更為1000。",
            "【进化时】本回合中，将对方场上1只等级不高于Lv.4的数码宝贝原本的DP变为1000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_set_base_dp(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::AddColor(Color::Yellow)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // NEW-5: on Silphymon's OWN turn it is also yellow (a yellow filter matches it); on the
    // opponent's turn it is red only. Revert NEW-5 (Modifier::AddColor / effective_colors / the
    // filter route) and the yellow filter never matches it.
    #[test]
    fn treated_as_yellow_on_your_turn_only() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-014"]));
        // On p0's turn (Silphymon's controller): a "yellow Digimon" filter (from p0's POV) matches it.
        g.turn = 0;
        let yours_yellow = crate::FilterData::your_digimon().color(Color::Yellow);
        assert_eq!(
            yours_yellow.legal(&g, &reg, 0),
            vec![1],
            "Silphymon is also yellow on its own turn"
        );
        // It is still red too.
        assert_eq!(
            crate::FilterData::your_digimon()
                .color(Color::Red)
                .legal(&g, &reg, 0),
            vec![1]
        );
        // On the OPPONENT's turn the [Your Turn] gate closes → red only, no longer yellow.
        g.turn = 1;
        assert!(
            yours_yellow.legal(&g, &reg, 0).is_empty(),
            "not yellow on the opponent's turn"
        );
        assert_eq!(
            crate::FilterData::your_digimon()
                .color(Color::Red)
                .legal(&g, &reg, 0),
            vec![1]
        );
    }

    // [When Digivolving] (BT01-C): change an opponent Lv.≤4 Digimon's original DP to 1000.
    #[test]
    fn when_digivolving_changes_original_dp_to_1000() {
        static BASE: CardDef = CardDef {
            number: "T-BASE",
            name: "Basemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BASE"])); // red Lv.4 base → digivolve into Silphymon
        g.players[0].hand = vec!["BT3-014".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // a Lv.4 6000-DP opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            1000,
            "the opponent's original DP was changed to 1000"
        );
    }
}
