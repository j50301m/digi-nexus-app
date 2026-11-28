//! BT22-016 Mcmon（エムシーモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / Stnd./Appmon / Navi / [Broadcasting].
//! Digivolve: Blue Lv.2: Cost 0.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Appmon] trait and 1 card with
//!     the [Entertainment] or [Awakening] trait among them to the hand. Return the rest to the bottom
//!     of the deck.
//!   [Link DP] +2000 DP
//!   [Link Condition] ＜Link＞ [Appmon] trait: Cost 1
//!   [Link Effect] [When Linking] Trash any 1 digivolution card of 1 of your opponent's Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: (no official Q&A)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt22_016::GROUP_APPMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt22_016::GROUP_ENT_AWAKE;

use crate::decision::prompt::catalog::bt22_016::ADD_APPMON;
use crate::decision::prompt::catalog::bt22_016::ADD_ENT_AWAKE;
use crate::decision::prompt::catalog::bt22_016::TRASH_TARGET;
fn is_appmon(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt22_016::TRAIT_EXACT_1.matches(&d)
}
fn is_ent_or_awake(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt22_016::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt22_016::TRAIT_EXACT_3.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last `Vec` element; `o < look <= len` ⇒ index safe.
            // ONE window: slot 1 an [Appmon]-trait card, slot 2 an [Entertainment]/[Awakening]
            // card — each mandatory when present; "a DIFFERENT revealed card" is the window's
            // unconditional cross-role exclusion.
            let appmon_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, is_appmon);
            let ea_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, is_ent_or_awake);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_APPMON.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_APPMON.clone()),
                            eligible: appmon_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_ENT_AWAKE.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ENT_AWAKE.clone()),
                            eligible: ea_offsets,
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

/// `[Link Effect] [When Linking]`: trash 1 digivolution card of 1 opponent Digimon (mandatory).
fn when_linking_trash(ctx: &Ctx) -> RunResult {
    // Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing. (§1-3-2 do-what-you-can.)
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_TARGET)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashChosenDigivolution {
        iid: target,
        count: Declared::Fixed(1),
        digiburst: false,
        selected: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-016",
    name: "エムシーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Appmon] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["アプモン"],
            ..DigivolveReq::EMPTY
        },
    ],
    // [Appmon] (form) + [Navi] (attribute, carried as a trait) + [Broadcasting] (digi-type).
    traits: &[crate::TypeTrait::BROADCASTING],
    attribute: Attribute::Navi,
    form: Form::AppStandard,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 2000,
    effect_texts: &[
        EffectText {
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Appmon] trait and 1 card with the [Entertainment] or [Awakening] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「アプモン」を持つカード1枚と特徴に「エンタメ」/「覚醒」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「APP獸」特徵的卡片和1張擁有「娛樂」/「覺醒 」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“应用兽”特征的卡牌和1张拥有“娱乐”/“觉醒”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] Trash any 1 digivolution card of 1 of your opponent's Digimon.",
                "【リンク時】相手のデジモン1体の進化元を選んで1枚破棄する。",
                "【連線時】選擇並廢除1張對方1隻數碼寶貝的進化元卡。",
                "【链接时】选择并丢弃对方1只数码宝贝的1张进化源。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APPMON_CARD: CardDef = CardDef {
        number: "T-APP",
        name: "Appcard",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static ENT_CARD: CardDef = CardDef {
        number: "T-ENT",
        name: "Entcard",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        attribute: Attribute::Entertainment,
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A linkable [Appmon] host so `[When Linking]` can fire.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "Oppbase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn drive(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        r
    }

    // [On Play]: reveal Appmon + Entertainment + plain → add both matches, plain to deck bottom.
    #[test]
    fn on_play_adds_appmon_and_ent() {
        let reg = Registry::new(vec![&CARD, &APPMON_CARD, &ENT_CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT22-016".into()];
        // top→bottom: offsets 0/1/2 = APP / ENT / PLAIN (top = last element).
        g.players[0].deck = vec!["T-PLN".into(), "T-ENT".into(), "T-APP".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-APP"),
            "[Appmon] added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ENT"),
            "[Entertainment] added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|x| x.as_str()),
            Some("T-PLN"),
            "rest to bottom"
        );
    }

    // [Link Effect][When Linking]: link Mcmon onto an [Appmon] host → trash 1 opp digivolution card.
    #[test]
    fn when_linking_trashes_opp_digivolution() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP_BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-HOST"])); // the [Appmon] link host
        g.players[0].hand = vec!["BT22-016".into()];
        // Opponent Digimon with 1 digivolution card (T-OB under T-OB).
        g.players[1].battle.push(inst(10, &["T-OB", "T-OB"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let r = drive(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp on field");
        assert_eq!(opp.stack().len(), 1, "one digivolution card was trashed");
    }
}
