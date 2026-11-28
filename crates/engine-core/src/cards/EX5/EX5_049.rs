//! EX5-049 GrapLeomon（グラップレオモン） — Digimon / Black·Green / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Beastkin].
//! Digivolve: Black·Green Lv.4: Cost 4 (§4-24 dump row `["black","green"]` = TWO single-colour OR
//!   lines). [Special Digivolution Condition] [Digivolve] Lv.4 w/[Leomon] in name: Cost 3.
//! [Effect]
//!   ＜Fortitude＞ (When this Digimon with digivolution cards is deleted, play this card without
//!     paying the cost.)
//!   [On Play][When Digivolving] Return 1 of your opponent's Digimon with 4000 DP or less to the
//!     bottom of the deck.
//! [Inherited]
//!   [Your Turn] While this Digimon has [Leomon] in its name, it gains ＜Piercing＞.
//! [Security] (none)

use crate::card_query::catalog::ex5_049 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_049::RETURN_PICK;

/// Inherited `[Your Turn]`: while the HOST (`self_iid` for `Scope::This`) has [Leomon] in its name,
/// it gains ＜Piercing＞. Static name read → `DpAndKeyword` (recursion-safe).
fn host_leomon_piercing_condition(pctx: &PersistentCtx) -> bool {
    let Some(inst) = pctx.this_instance() else {
        return false;
    };
    top_card_def(pctx.game, pctx.registry, inst.iid())
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
}

/// `[On Play]`/`[When Digivolving]`: return 1 opponent Digimon with 4000 DP or less to the bottom of
/// the deck (mandatory when a target exists).
fn return_small_opponent(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(4000), false, &RETURN_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-049",
    name: "グラップレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed "Black·Green Lv.4 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Leomon] in name: Cost 3 (name-CONTAINS, §2-3-1-3).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("レオモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    properties: &[Property::Fortitude],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Return 1 of your opponent's Digimon with 4000 DP or less to the bottom of the deck.",
            "【登場時】【進化時】DP4000以下の相手のデジモン1体をデッキの下に戻す。",
            "【登場時】【進化時】將對方1隻DP值4000以下的數碼寶貝放回卡組下面。",
            "【登场时】【进化时】将对方1只DP不高于4000的数码宝贝放回到其卡组最下方。",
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
                run: |ctx| return_small_opponent(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_small_opponent(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: host_leomon_piercing_condition,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A small opponent Digimon (≤4000 DP) — a legal return target.
    static FOE_SMALL: CardDef = CardDef {
        number: "T-FSM",
        name: "FoeSmall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A big opponent Digimon (>4000 DP) — never a target.
    static FOE_BIG: CardDef = CardDef {
        number: "T-FBG",
        name: "FoeBig",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A host whose name contains [Leomon] (carries the inherited box when GrapLeomon is buried).
    static LEO_HOST: CardDef = CardDef {
        number: "T-LEO",
        name: "バンチョーレオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(4) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(4) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("レオモン") && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Fortitude));
    }

    // [On Play]: playing GrapLeomon returns the small (4000) opponent to the deck bottom; the big
    // (11000) stays. Revert-proof: without `ReturnToDeckBottom` the small Digimon would remain.
    #[test]
    fn on_play_returns_small_opponent_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &FOE_SMALL, &FOE_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-049".into()];
        g.players[1].battle.push(inst(10, &["T-FSM"])); // 4000 → returnable
        g.players[1].battle.push(inst(11, &["T-FBG"])); // 11000 → not returnable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000-DP opponent was returned"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-FSM"),
            "…to the bottom of the deck"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000-DP opponent stays"
        );
    }

    // A Black Lv.4 body with no [Leomon] in its name: it matches ONLY the printed Black Lv.4 line,
    // so the digivolve asks no line-choice question of its own.
    static SRC_LV4: CardDef = CardDef {
        number: "T-B4",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): the same ≤4000 return off a real Black Lv.4 digivolution.
    #[test]
    fn when_digivolving_returns_small_opponent_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &FOE_SMALL, &FOE_BIG, &SRC_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].hand = vec!["EX5-049".into()];
        g.players[0].deck = vec!["T-B4".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FSM"])); // 4000 → returnable
        g.players[1].battle.push(inst(11, &["T-FBG"])); // 11000 → never a target
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤4000 opponent left the battle area"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-FSM"),
            "…to the BOTTOM of its owner's deck"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000 opponent stays"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            6 - 4,
            "the Black Lv.4 line cost 4"
        );
    }

    // No ≤4000 target → the box is a no-op (the big Digimon survives, nothing returned).
    #[test]
    fn on_play_no_small_target_is_noop() {
        let reg = Registry::new(vec![&CARD, &FOE_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-049".into()];
        g.players[1].battle.push(inst(11, &["T-FBG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "no ≤4000 target → nothing returned"
        );
    }

    // Inherited [Your Turn]: a [Leomon]-named HOST carrying GrapLeomon gains ＜Piercing＞ on your turn;
    // a non-[Leomon] host does NOT; and the grant is off on the opponent's turn.
    #[test]
    fn inherited_grants_piercing_to_leomon_host_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &LEO_HOST, &PLAIN_HOST]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX5-049", "T-LEO"])); // host name contains "Leomon"
        g.players[0].battle.push(inst(2, &["EX5-049", "T-PLN"])); // host name has no "Leomon"
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "[Leomon] host gains ＜Piercing＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Piercing),
            "non-[Leomon] host does not"
        );
        g.turn = 1; // opponent's turn
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "[Your Turn] grant is off on the opponent's turn"
        );
    }
}
