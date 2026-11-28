//! EX7-074 Vortex Resonance（ヴォルテクス・レゾナンス） — Green/Yellow/Purple Option, use cost 3, [LIBERATOR].
//! [Effect]
//!   While you have a Digimon or Tamer with the [LIBERATOR] trait, you may ignore this card's color
//!     requirements.
//!   [Main] Reveal the top 3 cards of your deck. Add 1 card with the [LIBERATOR] trait among them to
//!     the hand. Return the rest to the bottom of the deck. Then, 1 of your Digimon may digivolve
//!     into a Digimon card in the hand with the digivolution cost reduced by 4.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] You may play 1 card with the [LIBERATOR] trait and a play cost of 4 or less
//!   from your hand or trash without paying the cost. Then, add this card to the hand.
//! Q&A:
//!   Q3873 — the colour waiver reads a [LIBERATOR] Digimon OR Tamer on the FIELD only; a [LIBERATOR]
//!     Digimon in the BREEDING area does NOT satisfy it (an effect can't reference the breeding area
//!     unless it says so, §3-4).
//!
//! - The main reveal is fully routed before its independent digivolution decision reads the fresh hand.
//!
//! - The security free play resolves as its own step so this card always returns to hand afterward.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex7_074::GROUP_LIBERATOR;

use crate::decision::prompt::catalog::ex7_074::ADD_LIBERATOR;

use crate::decision::prompt::catalog::ex7_074::DIGIVOLVE_HOST;
use crate::decision::prompt::catalog::ex7_074::DIGIVOLVE_INTO;

/// A [LIBERATOR]-trait card (the reveal-add target).
fn is_liberator(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex7_074::TRAIT_EXACT_1.matches(&d)
}

/// `color_waiver`: while the controller has a [LIBERATOR]-trait Digimon OR Tamer in the BATTLE area
/// (Q3873 — battle only, NOT breeding).
fn has_liberator(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid())
            .is_some_and(|d| (d.is_digimon() || d.is_tamer()) && is_liberator(&d))
    })
}

/// `[Main]`: reveal top 3 → add 1 [LIBERATOR] → return rest to deck bottom → then a host may
/// digivolve into a hand Digimon card at −4.
fn main_reveal_digivolve(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        route_reveal,
    ))
}

fn route_reveal(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    // Revealed in display order (offset 0 = deck top = the last Vec element).

    // (1) "Add 1 card with the [LIBERATOR] trait among them to the hand" — mandatory when present.
    let liberator_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, is_liberator);
    let added_offset: Option<DeckOffset> = if liberator_offsets.is_empty() {
        None
    } else {
        ctx.pick_grouped_from_revealed_prompt(
            &reveal,
            vec![RevealGroup {
                label: GroupLabel::Text(GROUP_LIBERATOR.clone()),
                eligible: liberator_offsets,
                min: 1,
                max: 1,
            }],
            &ADD_LIBERATOR,
        )?
        .into_iter()
        .next()
    };
    let mut ops = added_offset.map_or_else(Vec::new, |offset| {
        vec![Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: vec![offset],
        }]
    });
    ops.push(Op::ReturnRevealed {
        batch,
        to_top_offsets: vec![],
    });
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        Ok(plan_discounted_digivolve(ctx)?.map_or(Outcome::Nothing, Outcome::Sequence))
    }))
}

/// Plan the optional fresh-hand Digimon digivolution at −4.
fn plan_discounted_digivolve(ctx: &Ctx) -> Result<Option<Vec<Op>>, NeedDecision> {
    let hosts = ctx.all_digimons(Filter::your_digimon());
    if hosts.is_empty() {
        return Ok(None);
    }

    let hand_pool = |host: Iid| -> Vec<(usize, CardId)> {
        ctx.effect_digivolve_candidates(
            &host,
            CardZone::Hand,
            &crate::effect_evolution::catalog::ex7_074::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| d.printed_card_type() == CardType::Digimon,
        )
        .into_iter()
        .filter_map(|index| ctx.game.own_hand().get(index).cloned().map(|c| (index, c)))
        .collect()
    };

    let any_pair = hosts.iter().any(|h| !hand_pool(h.clone()).is_empty());
    if !any_pair {
        return Ok(None);
    }

    // Restrict host choices to those with at least one legal hand target.
    let usable_hosts: Vec<Iid> = hosts
        .into_iter()
        .filter(|h| !hand_pool(h.clone()).is_empty())
        .collect();
    let Some(host) = ctx
        .pick_from_iids_prompt(usable_hosts, 0, 1, &DIGIVOLVE_HOST)?
        .into_iter()
        .next()
    else {
        return Ok(None);
    };
    let pool = hand_pool(host.clone());
    let options: Vec<CardId> = pool.iter().map(|(_, card)| card.clone()).collect();
    let Some(&pick) = ctx
        .pick_from_cards_prompt(options, 1, 1, &DIGIVOLVE_INTO)?
        .first()
    else {
        return Ok(None);
    };
    let Some((hand_index, _)) = pool.get(pick) else {
        return Ok(None);
    };
    Ok(Some(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target: host,
        hand_index: *hand_index,
        payment: Payment::PrintedCost { discount: 4 },
        requirements: crate::effect_evolution::catalog::ex7_074::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

/// `[Security]`: optionally play 1 [LIBERATOR] card (play cost ≤4) from hand or trash for free, then
/// ALWAYS add THIS revealed card to the hand.
fn security_play_add(ctx: &Ctx) -> RunResult {
    // The security effect is already active; declining the play still adds this card to hand.
    match pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], |d| {
        liberator_le4(&d, &crate::card_query::catalog::ex7_074::TRAIT_EXACT_1)
    })? {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |_, _| {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        })),
        None => Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX7-074",
    name: "ヴォルテクス・レゾナンス",
    card_type: CardType::Option,
    colors: &[Color::Green, Color::Yellow, Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
    color_waiver: Some(has_liberator),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Reveal the top 3 cards of your deck. Add 1 card with the [LIBERATOR] trait among them to the hand. Return the rest to the bottom of the deck. Then, 1 of your Digimon may digivolve into a Digimon card in the hand with the digivolution cost reduced by 4.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「リベレイター」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、自分のデジモン1体を手札のデジモンカードに支払う進化コスト-4で進化できる。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「界放者」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，我方1隻數碼寶貝可以耗費進化消耗值-4進化成手牌中的數碼寶貝卡。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“界放者”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，可以将我方1只数码宝贝以需支付的进化费用-4进化成手牌中的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 card with the [LIBERATOR] trait and a play cost of 4 or less from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、特徴に「リベレイター」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「界放者」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“界放者”特征且登场费用不高于4的卡牌。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_reveal_digivolve(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_add(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [LIBERATOR] Lv.4 hand target (digivolves from a green Lv.3 for cost 4 → −4 = 0).
    static LIB4: CardDef = CardDef {
        number: "T-LIB4",
        name: "Lib4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static LIB6: CardDef = CardDef {
        number: "T-LIB6",
        name: "Lib6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 6,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    // A green Lv.3 host that LIB4 digivolves from.
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    // A [LIBERATOR] Tamer (colour-waiver satisfier / a non-Digimon reveal candidate).
    static LIBTAMER: CardDef = CardDef {
        number: "T-LIBT",
        name: "LibTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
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
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // The colour waiver reads a [LIBERATOR] Digimon OR Tamer in the BATTLE area (Q3873 — not breeding).
    #[test]
    fn color_waiver_reads_liberator_field_only() {
        let reg = Registry::new(vec![&CARD, &LIB4, &HOST3, &LIBTAMER, &PLAIN]);
        // A [LIBERATOR] Tamer on the field → waiver on.
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-LIBT"]));
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, 1, 0);
        assert!(
            has_liberator(&pctx),
            "a field [LIBERATOR] Tamer waives the colour requirement"
        );

        // A [LIBERATOR] Digimon in the BREEDING area does NOT satisfy it (Q3873).
        let mut g2 = base_game();
        g2.players[0].breeding.push(inst(1, &["T-HOST3"]));
        let pctx2 = PersistentCtx::test_unbudgeted(&g2, &reg, 1, 0);
        assert!(
            !has_liberator(&pctx2),
            "a breeding-area [LIBERATOR] does NOT waive (Q3873)"
        );

        // A non-[LIBERATOR] field Digimon does NOT satisfy it.
        let mut g3 = base_game();
        g3.players[0].battle.push(inst(1, &["T-PLAIN"]));
        let pctx3 = PersistentCtx::test_unbudgeted(&g3, &reg, 1, 0);
        assert!(
            !has_liberator(&pctx3),
            "a non-[LIBERATOR] field Digimon does not waive"
        );
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &LIB4, &LIB6, &HOST3, &LIBTAMER, &PLAIN])
    }

    /// Use Vortex Resonance from p0's hand with a [LIBERATOR] Lv.3 host (iid 1) out and the deck
    /// stacked so the top 3 are T-PLAIN, T-PLAIN, T-LIB4 (the tail is the deck TOP).
    fn use_option(script: &[Answer]) -> Game {
        let reg = reg();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-HOST3"]));
        g.players[0].hand = vec!["EX7-074".into()];
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-LIB4".into(),
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            script,
        );
        e.committed().clone()
    }

    // [Main]: the revealed [LIBERATOR] joins the hand and is immediately digivolved onto the host
    // with its cost-4 line reduced by 4 — so nothing is paid at all.
    #[test]
    fn main_adds_liberator_and_digivolves_at_discount() {
        let c = use_option(&[
            Answer::Indices(vec![0]),
            Answer::Indices(vec![0, 1]), // add the [LIBERATOR] among the revealed 3
            Answer::Bool(true),          // "may digivolve"
            Answer::Iids(vec![1]),       // the host
            Answer::Indices(vec![0]),    // digivolve into the just-added [LIBERATOR]
        ]);
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the host");
        assert_eq!(
            host.stack(),
            vec!["T-HOST3".to_string(), "T-LIB4".to_string()],
            "the card added by the reveal is what it digivolved into"
        );
        // 3 -> 0: the use cost of 3 is paid, and the cost-4 digivolve line is reduced by 4 to
        // nothing. While play_cost was None the whole card was free, which is what this
        // assertion used to record.
        assert_eq!(c.memory, 0);
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"EX7-074".to_string())
        );
    }

    #[test]
    fn main_pays_the_remaining_discounted_cost_from_the_fresh_hand() {
        let reg = reg();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-HOST3"]));
        g.players[0].hand = vec!["EX7-074".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-LIB6".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0, 1]),
                Answer::Bool(true),
                Answer::Iids(vec![1]),
                Answer::Indices(vec![0]),
            ],
        );
        let c = e.committed();
        assert_eq!(c.memory, -2, "use 3, then pay the scoped 6 − 4 cost");
        assert_eq!(
            c.next_digivolve_discount, 0,
            "no discount leaks to a later digivolve"
        );
    }

    #[test]
    fn main_decline_leaves_no_discount_for_a_later_digivolve() {
        let reg = reg();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-HOST3"]));
        g.players[0].hand = vec!["EX7-074".into()];
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-LIB4".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let gate = e.decision().expect("digivolve gate");
        assert_eq!(gate.prompt.label.as_ref(), Some(DIGIVOLVE_HOST.text()));
        assert_eq!(e.game().players[0].hand, ["T-LIB4"]);
        assert_eq!(
            e.game().players[0].deck,
            ["T-PLAIN", "T-PLAIN", "T-PLAIN", "T-PLAIN"],
            "the rest returned before the digivolve gate"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        assert_eq!(e.committed().next_digivolve_discount, 0);
    }

    #[test]
    fn rejected_digivolve_leaves_no_discount_for_the_next_one() {
        static LOCKED: CardDef = CardDef {
            number: "T-LOCKED",
            name: "LockedHost",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            traits: &[crate::TypeTrait::LIBERATOR],
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Restrict(Restriction::Digivolve)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LIB4, &LOCKED, &PLAIN]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-LOCKED"]));
        g.players[0].hand = vec!["EX7-074".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-LIB4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            // The engine's own candidate query answers "can this source digivolve at all", so a
            // source under a `Restriction::Digivolve` lock offers nothing and the digivolve half
            // asks nothing after the search.
            &[Answer::Indices(vec![0]), Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), &["T-LOCKED".to_string()]);
        assert_eq!(
            c.next_digivolve_discount, 0,
            "a refused payment scope cannot leak"
        );
    }

    // Declining the "may digivolve" leaves the reveal alone: the [LIBERATOR] sits in hand and the
    // other two revealed cards go to the BOTTOM of the deck.
    #[test]
    fn main_decline_digivolve_only_reveals() {
        let c = use_option(&[
            Answer::Indices(vec![0]),
            Answer::Indices(vec![0, 1]),
            Answer::Iids(vec![]),
        ]);
        assert_eq!(c.players[0].hand, vec!["T-LIB4".to_string()]);
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the host");
        assert_eq!(host.stack(), vec!["T-HOST3".to_string()], "no digivolve");
        assert_eq!(
            c.players[0].deck,
            vec![
                "T-PLAIN".to_string(),
                "T-PLAIN".to_string(),
                "T-PLAIN".to_string(),
                "T-PLAIN".to_string(),
            ],
            "the 2 unchosen cards went back under the deck (index 0 = bottom)"
        );
    }

    /// p1 attacks p0's player into a security stack whose only card is Vortex Resonance, with
    /// `hand` as p0's hand.
    fn check_security(hand: &[&str], script: &[Answer]) -> Game {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the opponent attacks, so it is p0's security that gets checked
        g.memory = -3;
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].security = vec!["EX7-074".into()];
        g.players[1].battle.push(inst(10, &["T-PLAIN"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            script,
        );
        e.committed().clone()
    }

    // [Security]: play a [LIBERATOR] with play cost ≤4 for free, then this card joins the hand.
    #[test]
    fn security_plays_liberator_then_adds_self() {
        let c = check_security(
            &["T-HOST3"],
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HOST3")),
            "the ≤4-cost [LIBERATOR] entered play"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["EX7-074".to_string()],
            "then this card was added to the hand"
        );
        assert!(c.players[0].security.is_empty());
        assert_eq!(c.memory, -3, "played without paying its cost 3");
    }

    // With no eligible card to play, the "Then, add this card to the hand" half still happens.
    #[test]
    fn security_adds_self_even_with_no_play() {
        let c = check_security(&[], &[]);
        assert_eq!(c.players[0].hand, vec!["EX7-074".to_string()]);
        assert!(c.players[0].battle.is_empty());
    }
}
