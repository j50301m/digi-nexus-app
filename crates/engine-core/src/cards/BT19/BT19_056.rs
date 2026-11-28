//! BT19-056 Monodramon（モノドラモン） — Black Digimon / Lv.3 / DP 1000 / play cost 3 / Rookie / Vaccine /
//!   [Mini Dragon].
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Dragonkin] or
//!           [Cyborg] trait and 1 [Ryo Akiyama] or [Device] trait Option card among them to the
//!           hand. Return the rest to the bottom of the deck.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//! Q&A:
//!   Q3115: "add as many as possible" — both adds are mandatory up to availability.
//!   Q3116: you may add 1 card with the [Dragonkin] OR [Cyborg] trait AND 1 card named [Ryo Akiyama]
//!          OR 1 Option card with the [Device] trait.

use crate::card_query::catalog::bt19_056 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt19_056::GROUP_DRAGONKIN_OR_CYBORG;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt19_056::GROUP_RYO_OR_DEVICE_OPTION;

use crate::decision::prompt::catalog::bt19_056::ADD_OPTION;
use crate::decision::prompt::catalog::bt19_056::ADD_TRAIT;

/// "a card with the [Dragonkin] or [Cyborg] trait" — the first add predicate (any card type).
fn dragonkin_or_cyborg(r: &RevealedCard) -> bool {
    r.matches_trait(&query::TRAIT_EXACT_1) || r.matches_trait(&query::TRAIT_EXACT_CYBORG)
}

/// "1 [Ryo Akiyama] or [Device] trait Option card" (Q3116) — a card NAMED Ryo Akiyama (any type,
/// §A7 alias-aware) OR an Option card carrying the [Device] trait.
fn ryo_or_device_option(r: &RevealedCard) -> bool {
    r.matches_name(&query::NAME_EXACT_3)
        || (r.is_option_card() && r.matches_trait(&query::TRAIT_EXACT_4))
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // ONE window: the [Dragonkin]/[Cyborg] add (Q3115/Q3116) and the "[Ryo Akiyama]
            // or [Device] Option" add are roles over the same reveal — "a DISTINCT revealed offset" is
            // the window's unconditional cross-role exclusion.
            let trait_offsets = revealed_offsets_where(&revealed, dragonkin_or_cyborg);
            let opt_offsets = revealed_offsets_where(&revealed, ryo_or_device_option);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_TRAIT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_DRAGONKIN_OR_CYBORG.clone()),
                            eligible: trait_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_OPTION.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_RYO_OR_DEVICE_OPTION.clone()),
                            eligible: opt_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-056",
    name: "モノドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINI_DRAGON],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Dragonkin] or [Cyborg] trait and 1 [Ryo Akiyama] or [Device] trait Option card among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「竜人型」/「サイボーグ型」を持つカード1枚と、「秋山遼」か特徴に「デヴァイス」を持つオプションカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「龍人型」/「生化型」特徴的卡片和1張「秋山遼」或擁有「裝置」特徵的行動卡加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“龙人型”/“改造型”特征的卡牌和1张“秋山辽”或拥有“装置”特征的选项卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dragonkin]-trait Digimon (eligible for clause 1).
    static DRAGON: CardDef = CardDef {
        number: "T-DR",
        name: "ストライクドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DRAGONKIN],
        ..CardDef::EMPTY
    };
    // A [Device]-trait Option card (eligible for clause 2).
    static DEVICE_OPT: CardDef = CardDef {
        number: "T-DEV",
        name: "キング・デヴァイス",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DEVICE],
        ..CardDef::EMPTY
    };
    // A [Device]-trait DIGIMON — NOT eligible for clause 2 (Option-only side), eligible for nothing
    // here (no Dragonkin/Cyborg either).
    static DEVICE_DIGI: CardDef = CardDef {
        number: "T-DEVD",
        name: "Devicemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DEVICE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // [On Play]: reveal 3 = Dragon(o0), DeviceOpt(o1), Filler(o2). Add the Dragonkin Digimon AND the
    // [Device] Option to hand; the filler returns to the deck bottom.
    #[test]
    fn on_play_adds_both_filters() {
        let reg = Registry::new(vec![&CARD, &DRAGON, &DEVICE_OPT, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT19-056".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-DEV".into(), "T-DR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DR".to_string()),
            "Dragonkin Digimon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DEV".to_string()),
            "[Device] Option added"
        );
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|x| x == "T-DR" || x == "T-DEV"),
            "added cards left the deck"
        );
    }

    // Clause 2 requires an OPTION for the [Device] side: a [Device] DIGIMON does not qualify (Q3116
    // — the [Device] half is "Option card"). With only a Dragon + Device-Digimon, only clause 1 adds.
    #[test]
    fn device_must_be_an_option_card() {
        let reg = Registry::new(vec![&CARD, &DRAGON, &DEVICE_DIGI, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT19-056".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-DEVD".into(), "T-DR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DR".to_string()),
            "Dragonkin Digimon added"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DEVD".to_string()),
            "a [Device] DIGIMON is not an eligible clause-2 add"
        );
    }

    // Inherited [All Turns] +1000 DP: active on either player's turn.
    #[test]
    fn inherited_dp_all_turns() {
        let reg = Registry::new(vec![&CARD, &DRAGON]);
        let mut g = Game::new();
        g.next_iid = 30;
        // top = Strikedramon (5000), under = Monodramon → +1000 always.
        g.players[0].battle.push(inst(1, &["BT19-056", "T-DR"]));
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000, "+1000 on your turn");
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "+1000 on the opponent's turn too"
        );
    }
}
