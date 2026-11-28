//! ST20-02 Biyomon（ピヨモン） — Red Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Bird][ADVENTURE], Vaccine.
//! Digivolve: (a) [Special Digivolution Condition] Lv.2 w/[ADVENTURE] trait: Cost 0 (effect text)
//!            (b) Red Lv.2: Cost 0 (the printed cost-area line. An earlier pass
//!                dropped it, believing the crawler had garbled the cost to 0; nothing was
//!                garbled — a promo printing was overwriting this card's base row).
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[ADVENTURE] trait: Cost 0
//!         [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with the [ADVENTURE]
//!         trait and 1 such Tamer card or Option card among them to the hand. Return the rest to
//!         the bottom of the deck.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::st20_02::GROUP_ADVENTURE_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::st20_02::GROUP_ADVENTURE_TAMER_OPTION;

use crate::decision::prompt::catalog::st20_02::REVEAL_PROMPT;

fn adventure(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::st20_02::TRAIT_EXACT_1.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // The full revealed set in display order (index 0 = deck top = offset 0 for owned reveal routing), so
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // "Add 1 [ADVENTURE] Digimon AND 1 such Tamer or Option card" — disjoint groups (by card
            // type), each mandatory when present (min 1 is clamped to the group's eligible count).
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_ADVENTURE_DIGIMON.clone()),
                    eligible: eligible_where(&|d| {
                        d.card_type() == CardType::Digimon && adventure(d)
                    }),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_ADVENTURE_TAMER_OPTION.clone()),
                    eligible: eligible_where(&|d| {
                        (d.is_tamer_card() || d.is_option_card()) && adventure(d)
                    }),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST20-02",
    name: "ピヨモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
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
    traits: &[crate::TypeTrait::BIRD, crate::TypeTrait::ADVENTURE],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with the [ADVENTURE] trait and 1 such Tamer card or Option card among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「アドベンチャー」を持つデジモンカード1枚と特徴に「アドベンチャー」を持つテイマーカード/オプションカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「大冒險」特徵的數碼寶貝卡和1張擁有「大冒險」特徵的馴獸師卡/行動卡加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“大冒险”特征的数码宝贝卡牌和1张拥有“大冒险”特征的驯兽师卡牌/选项卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ADV_DIG: CardDef = CardDef {
        number: "T-AD",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static ADV_TAMER: CardDef = CardDef {
        number: "T-AT",
        name: "Advtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static ADV_OPT: CardDef = CardDef {
        number: "T-AO",
        name: "Advoption",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: top 3 = [ADVENTURE Digimon, ADVENTURE Tamer, ADVENTURE Option]. ONE combined
    // grouped popup; Tamer AND Option are both eligible for the second group; the unchosen
    // Option returns to the deck bottom.
    #[test]
    fn on_play_adds_one_adventure_digimon_and_one_tamer_or_option() {
        let reg = Registry::new(vec![&CARD, &ADV_DIG, &ADV_TAMER, &ADV_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST20-02".into()];
        // tail = top: top3 (top→down) = T-AD(o0), T-AT(o1), T-AO(o2).
        g.players[0].deck = vec!["T-AO".into(), "T-AT".into(), "T-AD".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        match e.decision().map(|d| &d.kind) {
            Some(DecisionKind::ChooseGrouped {
                options, groups, ..
            }) => {
                assert_eq!(options.len(), 3);
                assert_eq!(groups[0].eligible, vec![0], "the [ADVENTURE] Digimon group");
                assert_eq!(
                    groups[1].eligible,
                    vec![1, 2],
                    "the Tamer/Option group lists BOTH the Tamer and the Option"
                );
            }
            other => panic!("expected ChooseGrouped, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AD".to_string())
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AT".to_string())
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-AO".to_string()],
            "the rest went to the deck bottom"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST20-02")),
            "Biyomon was played"
        );
    }

    // No [ADVENTURE] card among the revealed 3 → both groups empty → no prompt at all; all 3
    // return to the deck bottom.
    #[test]
    fn on_play_with_no_adventure_cards_adds_nothing() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST20-02".into()];
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-F".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no eligible card ⇒ no decision"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "nothing was added to the hand"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "all revealed cards returned to the deck"
        );
    }

    // Only the Digimon group has a candidate: the add is do-what-you-can (§1-3-2) — the
    // Tamer/Option half simply adds nothing.
    #[test]
    fn on_play_with_only_a_digimon_candidate_adds_just_it() {
        let reg = Registry::new(vec![&CARD, &ADV_DIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST20-02".into()];
        // tail = top: top3 = T-AD(o0), T-F(o1), T-F(o2).
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-AD".into()];
        let mut e = Engine::new(g, &reg);
        let r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AD".to_string())
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the two fillers went to the deck bottom"
        );
    }

    // Inherited [Your Turn] +2000 DP — live only on the controller's turn.
    #[test]
    fn inherited_your_turn_plus_2000_dp() {
        let reg = Registry::new(vec![&CARD, &ADV_DIG]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["ST20-02", "T-AD"]));
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "your turn: 2000 + 2000"
        );
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000,
            "opponent's turn: no buff"
        );
    }
}
