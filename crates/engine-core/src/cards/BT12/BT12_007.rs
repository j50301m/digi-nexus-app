//! BT12-007 Guilmon（ギルモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Reptile], Virus.
//! Digivolve: Red Lv.2: Cost 0.
//! [Effect] [On Play] Reveal the top 4 cards of your deck. Add all [Takato Matsuki] among them to your
//!          hand. Place the rest at the bottom of your deck in any order.
//! [Inherited] [Your Turn] While this Digimon has [Growlmon] or [Gallantmon] in its name, it gets
//!             +2000 DP.
//! [Security] (none)

use crate::card_query::catalog::bt12_007 as query;
use crate::cards::prelude::*;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // "Add all [Takato Matsuki]" — every revealed card named [Takato Matsuki] goes to hand.
            let to_hand_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, |d| d.matches_name(&query::NAME_EXACT_1));
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// inherited `[Your Turn]` +2000 DP while the carrier's name contains [Growlmon] or [Gallantmon].
fn dp_while_growlmon_or_gallantmon_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-007",
    name: "ギルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE],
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
            "[On Play] Reveal the top 4 cards of your deck. Add all [Takato Matsuki] among them to your hand. Place the rest at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の「松田啓人」全てを手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中的「松田啟人」全數加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中的所有“松田启人”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: dp_while_growlmon_or_gallantmon_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAKATO: CardDef = CardDef {
        number: "T-TAK",
        name: "松田啓人",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GROWLMON: CardDef = CardDef {
        number: "T-GROW",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 4, add all [Takato Matsuki], rest to deck bottom.
    #[test]
    fn on_play_adds_all_takato() {
        let reg = Registry::new(vec![&CARD, &TAKATO, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT12-007".into()];
        // top 4 = TAKATO, FILLER, TAKATO, FILLER (tail = top).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-TAK".into(),
            "T-FILL".into(),
            "T-TAK".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-TAK").count(),
            2,
            "added both [Takato Matsuki]"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "fillers not added"
        );
    }

    // inherited [Your Turn]: a [Growlmon]-name top over Guilmon → +2000 on your turn.
    #[test]
    fn inherited_dp_while_growlmon() {
        let reg = Registry::new(vec![&CARD, &GROWLMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT12-007", "T-GROW"])); // Growlmon top
        g.players[0].battle.push(inst(2, &["BT12-007", "T-FILL"])); // non-matching top
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "5000 + 2000 [Growlmon]"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 2000);
        assert_eq!(crate::effective_dp(&g, &reg, 2), 2000, "non-matching top");
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000, "[Your Turn] only");
    }
}
