//! BT24-020 Gomamon（ゴマモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine /
//!   [Sea Beast]/[Iliad]/[ADAMAS]/[TS].
//! Digivolve: Blue Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with the [Sea Beast] or
//!     [Shaman] trait or [Aqua] or [Sea Animal] in any of its traits and 1 card with the [TS]
//!     trait among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When this Digimon unsuspends, if you have 7 or fewer cards in
//!     your hand, ＜Draw 1＞.
//! Security: (none)

use crate::card_query::catalog::bt24_020 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_020::GROUP_SEA_FAMILY;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_020::GROUP_TS;

use crate::decision::prompt::catalog::bt24_020::ADD_SEA;
use crate::decision::prompt::catalog::bt24_020::ADD_TS;

/// Group-A predicate: 「特徴に「水棲」を含むか特徴に「海獣型」/「神人型」を持つデジモンカード」.
fn sea_family_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && (d.matches_trait(&query::TRAIT_EXACT_1)
            || d.matches_trait(&query::TRAIT_EXACT_2)
            || has_aqua_trait(d, &crate::card_query::catalog::bt24_020::TRAIT_CONTAINS_1))
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // ONE window: group A the sea-family Digimon card, group B "1 card with the [TS]
            // trait" — "two distinct cards" is the window's unconditional cross-role exclusion.
            let sea_offsets = revealed_offsets_where(&reveal, sea_family_digimon);
            let ts_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt24_020::TRAIT_EXACT_3.matches(&d)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_SEA.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_SEA_FAMILY.clone()),
                            eligible: joint_first_role_cands(&sea_offsets, &ts_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_TS.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_TS.clone()),
                            eligible: ts_offsets,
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

/// Inherited `[Your Turn][OPT]`: when THIS Digimon unsuspends, if hand ≤ 7 → ＜Draw 1＞.
fn inherited_unsuspend_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|member| Some(member.iid.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing); // "this Digimon"
    }
    let hand_len = ctx.game.hand_len(ctx.controller);
    if hand_len > 7 {
        return Ok(Outcome::Nothing); // "if you have 7 or fewer cards in your hand"
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-020",
    name: "ゴマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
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
        // [Special Digivolution Condition] Lv.2 w/[TS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["TS"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SEA_BEAST,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::ADAMAS,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon unsuspends, if you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【自分のターン】[ターンに1回]このデジモンがアクティブになったとき、自分の手札が7枚以下なら、≪1ドロー≫。",
                "【我方回合】［每回合1次］此數碼寶貝為活動狀態時，若我方手牌在7張卡片以下，《1抽》。",
                "【我方的回合】[每回合1次]当此数码宝贝转换为活跃状态时，若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with the [Sea Beast] or [Shaman] trait or [Aqua] or [Sea Animal] in any of its traits and 1 card with the [TS] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「水棲」を含むか特徴に「海獣型」/「神人型」を持つデジモンカード1枚と特徴に「TS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張含有「水棲」特徵或擁有「海獸型」/「神人型」特徵的數碼寶貝卡和1張擁有「TS」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张特征中包含“水栖”或拥有“海兽型”/“神人型”特征的数码宝贝卡牌和1张拥有“TS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| on_play_reveal(ctx),
            },
        ),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_unsuspend_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Aquabeast] Digimon — matches group A ONLY via the 「水棲」 fragment.
    static AQUA: CardDef = CardDef {
        number: "T-AQU",
        name: "Aquamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::AQUABEAST],
        ..CardDef::EMPTY
    };
    // A [TS] Tamer — matches group B (any card type).
    static TSTAM: CardDef = CardDef {
        number: "T-TST",
        name: "Tstamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: reveal 3 — one Aqua-substring Digimon + one [TS] card to hand, rest bottom.
    #[test]
    fn on_play_adds_sea_family_and_ts() {
        let reg = Registry::new(vec![&CARD, &AQUA, &TSTAM, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT24-020".into()];
        // deck tail = top: reveal window (top→down) = AQU, TST, FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-TST".into(), "T-AQU".into()];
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
            c.players[0].hand.iter().any(|x| x == "T-AQU"),
            "added the [Aqua]-substring Digimon"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TST"),
            "added the [TS] card"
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

    // Inherited [Your Turn][OPT]: the buried Gomamon's carrier unsuspends in ITS controller's
    // unsuspend phase → hand ≤ 7 → Draw 1.
    #[test]
    fn inherited_draws_on_unsuspend_when_hand_small() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn; passing runs p0's unsuspend phase
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -1; // p1 side, so p1's turn doesn't auto-end before the Pass
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-020", "T-CAR"], true)); // buried + SUSPENDED
        g.players[0].deck = vec!["T-FILL".into(); 5]; // turn draw + the effect draw
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // p1's turn ends → p0 unsuspend phase → trigger
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        // p0's start-of-turn draw (1) + the inherited draw (1) = hand 2.
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "turn draw + inherited ＜Draw 1＞"
        );
        assert_eq!(c.players[0].deck.len(), 3, "two cards left the deck");
    }

    // With more than 7 cards in hand the inherited draw does NOT fire.
    #[test]
    fn inherited_no_draw_with_full_hand() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -1;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-020", "T-CAR"], true));
        // The trigger resolves in the UNSUSPEND phase (before the turn draw): 8 in hand > 7 →
        // no effect draw; the start-of-turn draw then makes it 9.
        g.players[0].hand = vec!["T-FILL".into(); 8];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        assert_eq!(
            c.players[0].hand.len(),
            9,
            "only the start-of-turn draw happened"
        );
    }

    // Joint satisfiability (§1-3-2 "as many as possible"): the overlap card (in BOTH roles'
    // candidate sets) is revealed ON TOP of a first-role-only card while the second role has no
    // other candidate. LOAD-BEARING ordering: without the pre-filter the greedy answer takes the
    // overlap card for role 1 and starves role 2 — with it, both adds happen.
    #[test]
    fn overlap_prefilter_keeps_second_role_fillable() {
        static OVERLAP: CardDef = CardDef {
            number: "T-OVL",
            name: "ゴマモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::SEA_BEAST, crate::TypeTrait::TS],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "イッカクモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::SEA_BEAST],
            ..CardDef::EMPTY
        };
        static FILLX: CardDef = CardDef {
            number: "T-FLX",
            name: "Fillx Testmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OVERLAP, &AONLY, &FILLX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 60;
        g.players[0].hand = vec!["BT24-020".into()];
        // tail = top: OVERLAP(o0), AONLY(o1), then filler.
        g.players[0].deck = vec!["T-FLX".into(), "T-AON".into(), "T-OVL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-AON"),
            "the first-role-only card fills role 1"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OVL"),
            "the overlap card is kept for (and added by) role 2"
        );
    }
}
