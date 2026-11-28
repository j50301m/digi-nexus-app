//! ST21-06 MagnaAngemon（ホーリーエンジェモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//! [Archangel]/[ADVENTURE], Vaccine, rarity SR.
//! Digivolve: (a) [Special Digivolution Condition] Lv.4 w/[ADVENTURE] trait: Cost 3
//!            (b) Yellow Lv.4: Cost 3
//! Effect: [On Play] [When Digivolving] Place 1 of your opponent's 6000 DP or lower Digimon as
//!         the top security card. For every 2 colors your Tamers have, add 2000 to this
//!         effect's DP maximum.
//!         [Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of
//!         them have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn.
//!         Then, 1 of your Digimon may attack.
//! Inherited: ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this
//!            Digimon gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)
//! Security: (none)
//!

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st21_06::PLACE_PICK;

fn place_low_dp_top_security(ctx: &Ctx) -> RunResult {
    // Snapshot before any op applies (pure model): distinct colours across ALL your battle
    // Tamers — UNfiltered "your Tamers"; each 2 colours relax the DP cap by 2000.
    let colors = tamer_total_colors(ctx.game, ctx.registry, ctx.controller, |_| true);
    let cap = 6000 + 2000 * (colors as i32 / 2);
    // Mandatory single pick; `Filter::max_dp` matches EFFECTIVE DP (§2-5). Empty → skip.
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &PLACE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    // Face down onto the target's OWNER's security top (zh-Hans「其安防区最上方」; §3-1-3-5).
    Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
        iid: target,
        top: true,
        face_up: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST21-06",
    name: "ホーリーエンジェモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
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
    traits: &[crate::TypeTrait::ARCHANGEL, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Place 1 of your opponent's 6000 DP or lower Digimon as the top security card. For every 2 colors your Tamers have, add 2000 to this effect's DP maximum.",
                "【登場時】【進化時】DP6000以下の相手のデジモン1体をセキュリティの上に置く。自分のテイマーの色2色ごとに、この効果のDP上限+2000。",
                "【登場時】【進化時】將對方1隻DP值6000以下的數碼寶貝放置在安全區上面。我方馴獸師每有2種顏色，此效果的DP上限+2000。",
                "【登场时】【进化时】将对方1只DP不高于6000的数码宝贝置于其安防区最上方。我方的驯兽师每有2种颜色，此效果的DP上限+2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of them have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn. Then, 1 of your Digimon may attack.",
                "【自分のターン】[ターンに1回]他の自分のデジモンが登場/進化したとき、そのデジモンが特徴に「アドベンチャー」を持つなら、ターン終了まで、自分のデジモン1体は≪連携≫を得る。その後、自分のデジモン1体でアタックできる。",
                "【我方回合】［每回合1次］我方其他數碼寶貝登場/進化時，若該數碼寶貝擁有「大冒險」特徵，在回合結束前，我方1隻數碼寶貝獲得《聯手》。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝登场/进化时，若该数码宝贝拥有“大冒险”特征，则直到回合结束为止，我方的1只数码宝贝获得《联协》效果。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_low_dp_top_security(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_low_dp_top_security(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    adventure_ally_alliance_then_attack(
                        ctx,
                        &crate::card_query::catalog::st21_06::TRAIT_EXACT_1,
                    )
                },
            },
        ),
    ],
    persistent: &[INHERITED_ALLIANCE],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Two-colour Tamers WITHOUT the [ADVENTURE] trait — proves the cap scaling uses the
    // UNfiltered "your Tamers" count (4 distinct colours → cap 6000 + 4000 = 10000).
    static TAMER_RG: CardDef = CardDef {
        number: "T-TRG",
        name: "Tamer RG",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TAMER_YB: CardDef = CardDef {
        number: "T-TYB",
        name: "Tamer YB",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow, Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE6000: CardDef = CardDef {
        number: "T-F6",
        name: "Foemon 6000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE7000: CardDef = CardDef {
        number: "T-F7",
        name: "Foemon 7000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE9000: CardDef = CardDef {
        number: "T-F9",
        name: "Foemon 9000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE11000: CardDef = CardDef {
        number: "T-F11",
        name: "Foemon 11000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ADV3: CardDef = CardDef {
        number: "T-ADV3",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A plain Yellow Lv.4 WITHOUT [ADVENTURE] — the source the restored same-colour
    // cost-area line must accept (the [Special Digivolution Condition] trait line would reject it).
    static YEL4: CardDef = CardDef {
        number: "T-YEL4",
        name: "Yelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &TAMER_RG, &TAMER_YB, &FOE6000, &FOE7000, &FOE9000, &FOE11000, &SEC, &ADV3,
            &YEL4,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // 0 Tamer colours → the cap stays 6000, read on EFFECTIVE DP: a printed-7000 Digimon with a
    // −1000 buff qualifies, an unbuffed 7000 doesn't. The placed top card lands FACE DOWN on
    // the OPPONENT's (its owner's) security top; the instance leaves the field (§4-7-8).
    #[test]
    fn zero_colors_cap_6000_places_face_down_on_owners_security_top() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["ST21-06".into()];
        let mut debuffed = inst(7, &["T-F7"]);
        debuffed.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-1000),
            crate::DurationData::ThisTurn, // 7000 − 1000 = 6000 effective → within the cap
        ));
        g.players[1].battle = vec![inst(5, &["T-F6"]), inst(6, &["T-F7"]), debuffed];
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut options_seen: Option<Vec<crate::Iid>> = None;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&PLACE_PICK) =>
                {
                    options_seen = Some(options);
                    e.answer_choice(Answer::Iids(vec![5]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            options_seen,
            Some(vec![5, 7]),
            "6000 printed and 6000 EFFECTIVE qualify; the unbuffed 7000 doesn't"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "the placed Digimon left the field"
        );
        assert_eq!(
            (c.players[1].security)
                .iter()
                .map(|s| (s.card.number().clone(), s.faceup))
                .collect::<Vec<_>>(),
            ([
                SecCard::down(("T-SEC".to_string()).into()),
                SecCard::down(("T-F6".to_string()).into()),
            ])
            .iter()
            .map(|s| (s.card.number().clone(), s.faceup))
            .collect::<Vec<_>>(),
            "face down on the OPPONENT's security TOP (tail = §13 check side); count 1 → 2"
        );
        assert!(
            e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::LeftField {
                    to: Zone::Security,
                    ..
                }
            )),
            "the field→security move is a logged display fact"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same place-to-security body on
    // the digivolve trigger (a plain Yellow Lv.4 base matches only the printed line).
    #[test]
    fn when_digivolving_places_low_dp_on_security_top() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["T-YEL4"])];
        g.players[0].hand = vec!["ST21-06".into()];
        g.players[0].deck = vec!["T-YEL4".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle = vec![inst(5, &["T-F6"]), inst(6, &["T-F7"])];
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2), Answer::Iids(vec![5])], // the only ≤6000 opponent Digimon
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "the placed Digimon left the field"
        );
        assert_eq!(
            (c.players[1].security)
                .iter()
                .map(|s| (s.card.number().clone(), s.faceup))
                .collect::<Vec<_>>(),
            ([
                SecCard::down(("T-SEC".to_string()).into()),
                SecCard::down(("T-F6".to_string()).into()),
            ])
            .iter()
            .map(|s| (s.card.number().clone(), s.faceup))
            .collect::<Vec<_>>(),
            "face down on the OPPONENT's security TOP"
        );
        assert_eq!(c.memory, 10 - 3, "the printed Yellow Lv.4 line cost 3");
    }

    // 4 Tamer colours (UNfiltered count) → cap 6000 + 2·2000 = 10000: a 9000 DP Digimon is
    // pickable, an 11000 one is not.
    #[test]
    fn four_colors_relax_cap_to_10000() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(2, &["T-TRG"]), inst(3, &["T-TYB"])];
        g.players[0].hand = vec!["ST21-06".into()];
        g.players[1].battle = vec![inst(5, &["T-F9"]), inst(6, &["T-F11"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut options_seen: Option<Vec<crate::Iid>> = None;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&PLACE_PICK) =>
                {
                    options_seen = Some(options);
                    e.answer_choice(Answer::Iids(vec![5]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            options_seen,
            Some(vec![5]),
            "9000 ≤ 10000 qualifies; 11000 exceeds the relaxed cap"
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 5));
        assert_eq!(
            (c.players[1].security)
                .iter()
                .map(|s| (s.card.number().clone(), s.faceup))
                .collect::<Vec<_>>(),
            ([SecCard::down(("T-F9".to_string()).into())])
                .iter()
                .map(|s| (s.card.number().clone(), s.faceup))
                .collect::<Vec<_>>(),
            "the 9000 DP Digimon became the opponent's security top"
        );
    }

    // The shared box (mechanism fully covered in ST20-04/common): one happy path — an
    // [ADVENTURE] play grants ＜Alliance＞ for the turn.
    #[test]
    fn shared_box_grants_alliance() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["ST21-06"])];
        g.players[0].hand = vec!["T-ADV3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the optional attack
            };
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Alliance),
            "the box granted ＜Alliance＞ off the [ADVENTURE] play"
        );
    }

    // (B4): the printed Yellow-Lv.4 cost-area line was wrongly dropped (took the
    // crawler's cost:0 as garbage and discarded the whole row, colour+level included), so a plain
    // non-[ADVENTURE] yellow Lv.4 couldn't digivolve into MagnaAngemon. Restored → it now can; a
    // red Lv.4 still can't (neither the trait line nor the Yellow same-colour line accepts it).
    // Reverting the same-colour DigivolveReq makes the first assertion fail.
    #[test]
    fn same_colour_non_adventure_digivolves_via_restored_line() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["T-YEL4"]), inst(2, &["T-F6"])]; // yellow Lv.4 + red Lv.4
        g.players[0].hand = vec!["ST21-06".into()];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "a non-[ADVENTURE] yellow Lv.4 digivolves via the restored Yellow-Lv.4 line"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "a red Lv.4 still can't — neither [ADVENTURE] nor the Yellow same-colour line accepts it"
        );
    }
    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Alliance);
    }
}
