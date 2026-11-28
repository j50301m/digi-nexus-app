//! EX7-045 Jagamon（ジャガモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Vaccine, [Vegetation]/[NSp].
//! Digivolve: Black Lv.4: Cost 3.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.4 w/[NSp] trait: Cost 3.
//! [Effect]
//!   [On Play] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//!   [Opponent's Turn] All of your Digimon with the [NSp] trait gain ＜Blocker＞.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_045::DEDIGIV_PICK;

/// A Digimon with the [NSp] trait (the board-grant recipient predicate).
fn is_nsp(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::ex7_045::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`: ＜De-Digivolve 1＞ 1 opponent Digimon.
fn on_play_dedigivolve(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX7-045",
    name: "ジャガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[NSp] trait: Cost 3 (trait-slot convention).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::NSP],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
            "【登場時】相手のデジモン1体を≪退化1≫。",
            "【登場時】將對方1隻數碼寶貝《退化1》。",
            "【登场时】将对方的1只数码宝贝《退化1》。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_dedigivolve(ctx),
        },
    )],
    // [Opponent's Turn] all your [NSp] Digimon gain ＜Blocker＞ (board-wide grant, ST10-12 idiom).
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(is_nsp),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NSP_MON: CardDef = CardDef {
        number: "T-NSP",
        name: "Nspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OU",
        name: "Oppundermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [On Play]: ＜De-Digivolve 1＞ the chosen opponent Digimon (trashes its top dv card).
    #[test]
    fn on_play_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_UNDER]);
        let mut g = base_game();
        g.memory = 9; // above Jagamon's play cost 7
        g.players[0].hand = vec!["EX7-045".into()];
        g.players[1].battle.push(inst(20, &["T-OU", "T-OPP"])); // 1 dv card underneath
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("the de-digivolved Digimon is still on the board");
        assert_eq!(
            target.stack(),
            vec!["T-OU".to_string()],
            "＜De-Digivolve 1＞ removed the top card"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OPP"),
            "the removed top card went to its owner's trash"
        );
    }

    // No opponent Digimon ⇒ the [On Play] asks nothing at all.
    #[test]
    fn on_play_asks_nothing_without_an_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_UNDER]);
        let mut g = base_game();
        g.memory = 9;
        g.players[0].hand = vec!["EX7-045".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX7-045"))
        );
    }

    // [Opponent's Turn]: your [NSp] Digimon (and Jagamon itself) gain ＜Blocker＞; a non-[NSp] does not.
    // Revert-proof: flipping the turn gate or the `is_nsp` predicate drops these.
    #[test]
    fn opponent_turn_grants_blocker_to_nsp() {
        let reg = Registry::new(vec![&CARD, &NSP_MON, &PLAIN]);
        let mut g = base_game();
        g.turn = 1; // the OPPONENT's turn (p0 is Jagamon's controller)
        g.players[0].battle.push(inst(1, &["EX7-045"])); // Jagamon (itself [NSp])
        g.players[0].battle.push(inst(2, &["T-NSP"])); // a friendly [NSp] Digimon
        g.players[0].battle.push(inst(3, &["T-PLN"])); // a friendly NON-[NSp] Digimon
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "Jagamon itself (＜NSp＞) gains ＜Blocker＞"
        );
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "the friendly [NSp] Digimon gains ＜Blocker＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Blocker),
            "a non-[NSp] friendly does NOT gain ＜Blocker＞"
        );
    }

    // The grant is [Opponent's Turn]-only: off on the controller's own turn.
    #[test]
    fn no_blocker_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &NSP_MON]);
        let mut g = base_game();
        g.turn = 0; // the controller's own turn
        g.players[0].battle.push(inst(2, &["T-NSP"]));
        g.players[0].battle.push(inst(1, &["EX7-045"]));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "no ＜Blocker＞ on the controller's own turn"
        );
    }
}
