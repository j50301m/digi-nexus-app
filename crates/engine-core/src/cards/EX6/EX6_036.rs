//! EX6-036 Keramon（ケラモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Rookie / Unknown / [Unidentified].
//! Digivolve: Black Lv.2: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 Tamer card or Option card with [Diaboromon]
//!     in its text and 1 card with the [Unidentified] trait among them to the hand. Trash the rest.
//! [Inherited]
//!   [On Deletion] If this Digimon had the [Unidentified] trait, you may play 1 [Diaboromon] token
//!     without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)
//! [Security] (none)
//! Q&A: Q3758 — even if only ONE of the two categories is revealed, you still add that one. Q3759 —
//!   if BOTH a qualifying Tamer/Option-with-[Diaboromon]-in-text AND a [Unidentified] card are
//!   revealed, you MUST add both (add as many cards as possible — you can't decline an available add).

use crate::card_query::catalog::ex6_036 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex6_036::GROUP_DIABOROMON_TEXT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex6_036::GROUP_UNIDENTIFIED;

/// The [Diaboromon] token registry key (`cards/EX6/EX6_DiaboromonToken.rs`).
const DIABOROMON_TOKEN: &str = "EX6-DiaboromonToken";

use crate::decision::prompt::catalog::ex6_036::ADD_DIABO_TEXT;
use crate::decision::prompt::catalog::ex6_036::ADD_UNIDENTIFIED;
use crate::decision::prompt::catalog::ex6_036::PLAY_TOKEN_GATE;

/// Category-1: a Tamer OR Option card with [Diaboromon] in its printed text. The card-type gate is
/// this card's requirement; the text family is [`crate::has_diaboromon_in_text`] (which did not
/// exist when this was written — hence the local copy the residence guard later found).
fn is_diaboromon_text_tamer_or_option(r: &RevealedCard) -> bool {
    (r.is_tamer_card() || r.is_option_card())
        && crate::card_query::catalog::ex6_036::TEXT_DIABOROMON.matches(r)
}

/// Category-2: ANY card whose effective traits contain [Unidentified].
/// Asked of BOTH a revealed card (the add) and this Digimon's own top card (the inherited
/// `[On Deletion]` gate), so it takes the shared [`CardFacts`] view.
fn is_unidentified(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::PRINTED_1)
}

/// `[On Play]`: reveal top 3, add 1 Tamer/Option-with-[Diaboromon]-text card and 1 [Unidentified]
/// card (each mandatory when present, one physical card counted once), trash the rest.
fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            if revealed.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // ONE window: the [Diaboromon]-text add and the [Unidentified] add are roles over
            // the same reveal — "one physical card counted once" is the window's unconditional
            // cross-role exclusion.
            let diabo_offsets =
                revealed_offsets_where(&revealed, is_diaboromon_text_tamer_or_option);
            let unident_offsets = revealed_offsets_where(&revealed, is_unidentified);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_DIABO_TEXT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_DIABOROMON_TEXT.clone()),
                            eligible: diabo_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_UNIDENTIFIED.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_UNIDENTIFIED.clone()),
                            eligible: unident_offsets,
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
                rest: RevealRemainder::Trash,
            }]))
        },
    ))
}

/// Inherited `[On Deletion]`: if the deleted carrier had the [Unidentified] trait, optionally play 1
/// [Diaboromon] token for free. Read the current host, or its facts before actual deletion.
fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    if !ctx
        .acting_card_facts()
        .is_some_and(|facts| facts.matches_trait(&query::PRINTED_1))
    {
        return Ok(Outcome::Nothing);
    }
    if ctx.registry.get(DIABOROMON_TOKEN).is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&PLAY_TOKEN_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: DIABOROMON_TOKEN.to_string(),
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-036",
    name: "ケラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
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
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[
        EffectText {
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Tamer card or Option card with [Diaboromon] in its text and 1 card with the [Unidentified] trait among them to the hand. Trash the rest.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「ディアボロモン」の記述があるテイマーカード/オプションカードと特徴に「種族不明」を持つカード1枚ずつを手札に加える。残りは破棄する。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中有記載「超惡魔獸」的馴獸師卡/行動卡和擁有「種族不明」特徵的卡片各1張加入手牌。廢除其餘卡片。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“超恶魔兽”的驯兽师卡牌/选项卡牌和1张拥有“种族不明”特征的卡牌加入手牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If this Digimon had the [Unidentified] trait, you may play 1 [Diaboromon] token without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)",
                "【消滅時】このデジモンが特徴に「種族不明」を持っていたなら、「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン1体をコストを支払わずに登場できる。",
                "【消滅時】若此數碼寶貝擁有「種族不明」特徵，使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
                "【消灭时】若此数码宝贝拥有“种族不明”特征，则可以不支付费用登场1只“超恶魔兽”（数码宝贝·费用14·Lv.6·白色·究极体·不明·种族不明·DP3000）的替代卡。",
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_ex6_diaboromontoken::CARD as TOKEN;

    // A Tamer with [Diaboromon] in its text (stand-in for BT5-090 — same number so the predicate hits).
    static DIABO_TAMER: CardDef = CardDef {
        number: "BT5-090",
        name: "真田アラタ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UNIDENT: CardDef = CardDef {
        number: "T-UNID",
        name: "Unidentmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::UNIDENTIFIED],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // Q3759: BOTH categories present → add BOTH; the rest go to the TRASH.
    #[test]
    fn on_play_adds_both_categories_rest_to_trash() {
        let reg = Registry::new(vec![&CARD, &DIABO_TAMER, &UNIDENT, &PLAIN]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-036".into()];
        // Deck top→down: BT5-090 (offset 0), T-UNID (offset 1), T-PLAIN (offset 2).
        g.players[0].deck = vec![
            "T-PLAIN".into(), // deck bottom filler (not revealed)
            "T-PLAIN".into(), // revealed offset 2 (trashed)
            "T-UNID".into(),  // revealed offset 1
            "BT5-090".into(), // revealed offset 0 (top)
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT5-090".to_string()),
            "added the [Diaboromon]-text Tamer"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-UNID".to_string()),
            "added the [Unidentified] card"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PLAIN".to_string()),
            "the unadded revealed card went to the trash"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PLAIN".to_string()),
            "the plain card was not added"
        );
    }

    // Q3758: only the [Unidentified] card present → add just that one.
    #[test]
    fn on_play_adds_only_available_category() {
        let reg = Registry::new(vec![&CARD, &UNIDENT, &PLAIN]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-036".into()];
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-UNID".into(), // top
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-UNID".to_string()),
            "added the [Unidentified] card"
        );
    }

    // Inherited [On Deletion]: a deleted Keramon (has [Unidentified]) plays a [Diaboromon] token free.
    #[test]
    fn inherited_on_deletion_plays_token_when_had_unidentified() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &DELETER, &PLAIN]);
        let mut g = main_game();
        // iid 1: a plain top over a buried Keramon → the inherited box is live; the TOP has
        // [Unidentified]? We need the DELETED top to carry [Unidentified]. Put Keramon ON TOP so its
        // OWN top-box would also read, but the inherited box under a non-Unidentified top would not
        // fire (top not Unidentified). So delete a stack whose TOP is Keramon (Unidentified) carrying
        // another Keramon underneath supplying the inherited box.
        g.players[0].battle.push(inst(1, &["EX6-036", "EX6-036"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-DiaboromonToken")),
            "the deleted Keramon (had [Unidentified]) played a [Diaboromon] token"
        );
    }

    // Inherited [On Deletion] negative: if the deleted TOP is NOT [Unidentified], no token.
    #[test]
    fn inherited_on_deletion_no_token_when_top_not_unidentified() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &DELETER, &PLAIN]);
        let mut g = main_game();
        // A plain (non-Unidentified) top over a buried Keramon → the inherited box is live but the
        // deleted top card lacks [Unidentified] → the gate reads false.
        g.players[0].battle.push(inst(1, &["EX6-036", "T-PLAIN"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-DiaboromonToken")),
            "the deleted top lacked [Unidentified] → no token"
        );
    }
}
