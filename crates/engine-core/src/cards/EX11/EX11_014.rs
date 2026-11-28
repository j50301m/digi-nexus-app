//! EX11-014 Penguinmon（ペンモン） — Digimon / Blue·Yellow / Lv.3 / DP 2000 / play cost 3 / Rookie / Vaccine /
//!   [Avian]/[LIBERATOR].
//! Digivolve: Blue/Yellow Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Hiyarimon]: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 [Suzune Kazuki] and 1 [Ice-Snow] trait
//!     Digimon card among them to the hand. Return the rest to the bottom of the deck.
//!   (Rule) Trait: Has [Ice-Snow] Type.
//! [Inherited Effect]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)
//! (no official Q&A for this card)

use crate::card_query::catalog::ex11_014 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex11_014::GROUP_SUZUNE;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex11_014::GROUP_ICE_SNOW;

use crate::decision::prompt::catalog::ex11_014::ADD_ICE_SNOW;
use crate::decision::prompt::catalog::ex11_014::ADD_SUZUNE;

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Deck tail = top; the reveal window (top → down).
            // ONE window: the [Suzune Kazuki] add (name-exact, any card type) and the
            // [Ice-Snow]-trait DIGIMON add are roles over the same reveal — "one physical card can't fill
            // both" is the window's unconditional cross-role exclusion.
            let suzune_offsets =
                revealed_offsets_where(&reveal, |d| d.matches_name(&query::NAME_EXACT_1));
            let ice_offsets = revealed_offsets_where(&reveal, |d| {
                d.card_type() == CardType::Digimon
                    && crate::card_query::catalog::ex11_014::TRAIT_EXACT_1.matches(&d)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_SUZUNE.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_SUZUNE.clone()),
                            eligible: suzune_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_ICE_SNOW.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ICE_SNOW.clone()),
                            eligible: ice_offsets,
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
    number: "EX11-014",
    name: "ペンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24: the printed Blue/Yellow Lv.2 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Hiyarimon]: Cost 0 (name-exact, no colour gate).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ヒヤリモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AVIAN, crate::TypeTrait::LIBERATOR],
    rule_traits: &["氷雪型"],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 [Suzune Kazuki] and 1 [Ice-Snow] trait Digimon card among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の「輝月涼音」1枚と特徴に「氷雪型」を持つデジモンカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張「輝月涼音」和1張擁有「冰雪型」特徵的數碼寶貝卡加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张“辉月凉音”和1张拥有“冰雪型”特征的数码宝贝卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal(ctx),
        },
    )],
    persistent: &[Persistent {
        // Inherited ＜Jamming＞: the top wearing a buried Penguinmon can't be deleted in battles
        // against Security Digimon (§16-9).
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SUZUNE: CardDef = CardDef {
        number: "T-SUZ",
        name: "輝月涼音",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ICE_DGM: CardDef = CardDef {
        number: "T-ICE",
        name: "アイスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP4: CardDef = CardDef {
        number: "T-TOP4",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal top 3 — add the [Suzune Kazuki] + an [Ice-Snow] Digimon, rest to bottom.
    #[test]
    fn on_play_adds_suzune_and_ice_snow() {
        let reg = Registry::new(vec![&CARD, &SUZUNE, &ICE_DGM, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX11-014".into()];
        // deck tail = top: reveal window (top→down) = SUZ, ICE, FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-ICE".into(), "T-SUZ".into()];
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SUZ"),
            "added [Suzune Kazuki]"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ICE"),
            "added the [Ice-Snow] Digimon"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the rest went to the bottom"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the lone non-match at the bottom"
        );
    }

    // Inherited ＜Jamming＞ is granted to the carrier below the top.
    #[test]
    fn inherited_grants_jamming() {
        let reg = Registry::new(vec![&CARD, &TOP4]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-014", "T-TOP4"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}
