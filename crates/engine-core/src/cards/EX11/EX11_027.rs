//! EX11-027 Maquinamon（マキナモン） — Digimon / Green·Black / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Composite]/[LIBERATOR].
//! Digivolve: Green·Black Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Maquinamon] in text: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 [Maquinamon] and 1 card with [Maquinamon]
//!     in its text among them to the hand. Return the rest to the bottom of the deck. Then, you may
//!     link this Digimon or 1 [Maquinamon] in your hand to 1 of your other Digimon without paying
//!     the cost.
//!   (Rule) You can include up to 50 copies of cards with this card's card number in your deck.
//! [Link DP] +2000 DP
//! [Link Condition] ＜Link＞ [Maquinamon] in text: Cost 2
//! [Link Effect]
//!   [All Turns] When this Digimon would leave the battle area, by placing 1 of its link cards as
//!     its bottom digivolution card, it doesn't leave.
//! [Security] (none)
//!
//! References: Q5822, Q5823, Q5824, Q5846, §1-4-1-2, §1-4-1-3, §2-3-4-6.

use crate::card_query::catalog::ex11_027 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex11_027::GROUP_MAQUINAMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex11_027::GROUP_MAQUINAMON_IN_TEXT;

use crate::decision::prompt::catalog::ex11_027::REVEAL_INTEXT_PROMPT;
use crate::decision::prompt::catalog::ex11_027::REVEAL_MAQ_PROMPT;

use crate::decision::prompt::catalog::ex11_027::LINK_HOST_PICK;
use crate::decision::prompt::catalog::ex11_027::LINK_SOURCE_PICK;
use crate::decision::prompt::catalog::ex11_027::PREVENT_GATE;

/// "1 [Maquinamon]" — alias-aware exact name, distinct from the text-reference role.
fn is_maquinamon_named(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_MAQUINAMON)
}

/// `[On Play]`: reveal the top 3; add 1 [Maquinamon] + 1 card with [Maquinamon] in its text (two
/// distinct cards); rest to deck bottom; then the optional free link.
fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        route_revealed_then_link,
    ))
}

/// Choose roles from the held public reveal, then add/return it before the separate Link clause.
fn route_revealed_then_link(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
        revealed_offsets_where(&reveal, pred)
    };
    // ONE window: group A "add 1 [Maquinamon]" (name-contains) and group B "1 card
    // with [Maquinamon] in its text" are roles over the same reveal — "two distinct cards" is the
    // window's unconditional cross-role exclusion. The optional free LINK stays a separate
    // question after.
    let maq_offsets = offsets_where(&is_maquinamon_named);
    let intext_offsets = offsets_where(&|candidate| {
        crate::card_query::catalog::ex11_027::TEXT_MAQUINAMON.matches(candidate)
    });
    let sets = ctx.pick_roles_from_revealed_prompt(
        &reveal,
        vec![
            RevealRoleSpec {
                label: REVEAL_MAQ_PROMPT.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_MAQUINAMON.clone()),
                    eligible: maq_offsets,
                    min: 1,
                    max: 1,
                }],
            },
            RevealRoleSpec {
                label: REVEAL_INTEXT_PROMPT.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_MAQUINAMON_IN_TEXT.clone()),
                    eligible: intext_offsets,
                    min: 1,
                    max: 1,
                }],
            },
        ],
        &REVEAL_ROLES_WINDOW,
    )?;
    let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
    to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
    Ok(Outcome::then_sequence(
        vec![
            Op::AddRevealedToHand {
                batch: batch.clone(),
                offsets: to_hand_offsets,
            },
            Op::ReturnRevealed {
                batch,
                to_top_offsets: vec![],
            },
        ],
        |ctx, _| {
            // The post-reveal hand makes a newly added Maquinamon an ordinary, live Link source.
            Ok(ops_or_nothing(maybe_link(ctx)?.into_iter().collect()))
        },
    ))
}

/// The "you may link this Digimon or 1 [Maquinamon] in hand to 1 of your OTHER Digimon for free"
/// clause, read after the reveal has completely resolved.
fn maybe_link(ctx: &Ctx) -> Result<Option<Op>, NeedDecision> {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(None);
    };

    // Candidate hosts: your OTHER Digimon (host != self).
    let other_hosts: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|h| *h != me)
        .collect();
    if other_hosts.is_empty() {
        return Ok(None);
    }
    // Sources: THIS Digimon (its own top card becomes the link card) + every live hand [Maquinamon],
    // including one just added by the completed reveal, each kept only if SOME
    // other host passes its [Link Condition].
    // The battle source is named by iid throughout: the engine takes the top into the link slot
    // (`LinkCardSource::Battle { iid }`), answers the §10-1 [Link Condition] for it
    // (`link_condition_ok_top`) and resolves the face the pick shows (`PickFace::FieldTop`).
    let mut cands: Vec<(LinkCardSource, PickFace)> = Vec::new();
    if other_hosts
        .iter()
        .any(|h| ctx.link_condition_ok_top(&me, p, h))
    {
        cands.push((
            LinkCardSource::Battle { iid: me.clone() },
            PickFace::FieldTop(me),
        ));
    }
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx
                .registry
                .get(c)
                .is_some_and(|card| (is_maquinamon_named)(&card))
                && other_hosts.iter().any(|h| ctx.link_condition_ok(c, p, h))
            {
                cands.push((LinkCardSource::Hand(i), PickFace::Card(c.clone())));
            }
        }
    }
    if cands.is_empty() {
        return Ok(None);
    }
    let opts: Vec<PickFace> = cands.iter().map(|(_, f)| f.clone()).collect();
    let Some(&pos) = ctx
        .pick_from_faces_prompt(&opts, 0, 1, &LINK_SOURCE_PICK)?
        .first()
    else {
        return Ok(None);
    };
    let Some((source, face)) = cands.get(pos) else {
        return Ok(None);
    };
    let source = source.clone();
    // Valid hosts for the chosen card (OTHER Digimon passing its [Link Condition]).
    let valid_hosts: Vec<Iid> = other_hosts
        .into_iter()
        .filter(|h| match face {
            PickFace::Card(c) => ctx.link_condition_ok(c, p, h),
            PickFace::FieldTop(iid) => ctx.link_condition_ok_top(iid, p, h),
        })
        .collect();
    let Some(host) = ctx
        .pick_from_iids_prompt(valid_hosts, 1, 1, &LINK_HOST_PICK)?
        .first()
        .cloned()
    else {
        return Ok(None);
    };
    Ok(Some(Op::LinkCardWithPayment {
        host,
        source,
        payment: Payment::WithoutPaying, // 「コストを支払わずに」
    }))
}

/// `[Link Effect] [All Turns]`: when this Digimon (the HOST carrying this link card) would leave the
/// battle area, by placing 1 of its link cards as its bottom digivolution card, it doesn't leave.
static LINK_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // "when THIS Digimon would leave" — the poll visits other instances too; only the host carrying
        // this link card acts.
        if iid != host {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::PlaceLinkUnderThis),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-027",
    name: "マキナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24: the printed Green·Black Lv.2 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Maquinamon] in text: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            in_text: Some(TextToken::Maquinamon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COMPOSITE, crate::TypeTrait::LIBERATOR],
    link: Some(LinkReq {
        // [リンク条件]〈リンク〉「マキナモン」の記述がある — Q5846, so a host that carries the
        // token only in its printed text qualifies.
        in_text: Some(TextToken::Maquinamon),
        cost: 2,
        ..LinkReq::EMPTY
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 [Maquinamon] and 1 card with [Maquinamon] in its text among them to the hand. Return the rest to the bottom of the deck. Then, you may link this Digimon or 1 [Maquinamon] in your hand to 1 of your other Digimon without paying the cost.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「マキナモン」1枚と「マキナモン」の記述があるカード1枚を手札に加える。残りはデッキの下に戻す。その後、このデジモンか自分の手札の「マキナモン」1枚を他の自分のデジモン1体にコストを支払わずにリンクできる。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張「瑪奇納獸」和1張有記載「瑪奇納獸」的卡片加入手牌。其餘卡片放回卡組下面。之後，此數碼寶貝或我方手牌中1張「瑪奇納獸」不需耗費消耗值即可與我方1隻其他的數碼寶貝連線。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张“玛机那兽”和1张记述有“玛机那兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，可以不支付费用将此数码宝贝或我方手牌中的1张“玛机那兽”与我方另1只数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, by placing 1 of its link cards as its bottom digivolution card, it doesn't leave.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンのリンクカード1枚をこのデジモンの進化元の下に置くことで、離れない。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，將1張此數碼寶貝的連線卡片放置在此數碼寶貝的進化元下面，即不會離開。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可将此数码宝贝的1张链接卡牌置于此数码宝贝进化源最下方，并使此数码宝贝不会离开。",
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
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                stages: &LINK_PREVENT_STAGES,
            },
        ),
    ],
    // (Rule) "up to 50 copies of cards with this card's card number in your deck" — §2-3-4-6
    // (the deck-building copy limit BECOMES 50), escaping the §1-4-1-2 default of 4.
    deck_copy_limit: Some(50),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Maquinamon-named host with a ＜Link＞ box (so `link_condition_ok` passes — its name contains
    // "Maquinamon", satisfying Maquinamon's own name-gated [Link Condition]).
    static MAQ_HOST: CardDef = CardDef {
        number: "T-MAQH",
        name: "エクスマキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A plain non-Maquinamon Digimon (fails Maquinamon's name-gated [Link Condition]).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Deck fillers for the reveal.
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A p0 [Main] Option that deletes iid 1 (opens the WouldLeave prevent window by effect).
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g
    }

    // NEW-1 [On Play] link-this-Digimon path: reveal (empty deck skips the add), then link THIS
    // Maquinamon (iid 1) onto another of your Digimon (the Maquinamon-named host iid 2). After the
    // link, iid 1 is gone (its whole instance became the link card on iid 2).
    #[test]
    fn on_play_links_this_digimon_via_new1() {
        let reg = Registry::new(vec![&CARD, &MAQ_HOST]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-027".into()];
        g.players[0].battle.push(inst(2, &["T-MAQH"], &[])); // the OTHER host
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The reveal has no candidates (empty deck) → only the link gate + source/host picks.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Source pick: choose THIS Digimon (LinkCardSource::Battle) — option index 0.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host survives");
        assert!(
            host.links().iter().any(|l| l == "EX11-027"),
            "Maquinamon (this Digimon) became a link card on the OTHER host, got links {:?}",
            host.links()
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Maquinamon's own instance left the field"
        );
    }

    #[test]
    fn revealed_maquinamon_is_a_fresh_hand_link_source() {
        let reg = Registry::new(vec![&CARD, &MAQ_HOST, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-027".into()];
        g.players[0].battle.push(inst(2, &["T-MAQH"], &[]));
        g.players[0].deck = vec!["T-FILL".into(), "EX11-027".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_link = false;
        for _ in 0..30 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision").clone();
            if d.prompt.label.as_ref() == Some(&REVEAL_ROLES_WINDOW) {
                assert!(
                    e.game().players[0].deck.is_empty(),
                    "the revealed cards are held before roles"
                );
                assert!(e.game().players[0].hand.is_empty());
            }
            if d.prompt.label.as_ref() == Some(&LINK_SOURCE_PICK) {
                saw_link = true;
                assert_eq!(e.game().players[0].hand, vec!["EX11-027".to_string()]);
                assert_eq!(e.game().players[0].deck, vec!["T-FILL".to_string()]);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseRevealedRoles { .. } => {
                    // The exact-name Maquinamon can fill either role, but never both.
                    e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![]]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. }
                    if d.prompt.label.as_ref() == Some(&LINK_SOURCE_PICK) =>
                {
                    // The battle source is first; select the newly revealed hand Maquinamon second.
                    e.answer_choice(Answer::Indices(vec![1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(saw_link);
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.links().iter().any(|c| c == "EX11-027"))
        );
    }

    // NEW-3 [Link Effect] prevent: Maquinamon is a link card on a host that gets deleted by an
    // effect; the prevent moves a link card to the BOTTOM of the host's digivolution stack, and the
    // host SURVIVES.
    #[test]
    fn link_effect_prevents_host_leave_via_new3() {
        let reg = Registry::new(vec![&CARD, &MAQ_HOST, &DEL]);
        let mut g = base();
        // Host (iid 1) holds Maquinamon + a plain link card; a base top; getting deleted by T-DEL.
        let mut host = inst(1, &["T-MAQH"], &["EX11-027", "T-MAQH"]);
        host.suspended = false;
        g.players[0].battle.push(host);
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&PREVENT_GATE) {
                saw_gate = true;
            }
            // The `Op::PlaceLinkCardUnder { picked: true }` (2 links) asks WHICH link card to place.
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the prevent gate was offered");
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(me.is_some(), "the host didn't leave (prevented)");
        let me = me.unwrap();
        assert_eq!(
            me.links().len(),
            1,
            "1 link card was moved out of the link position as the cost"
        );
        // The moved link card is now the BOTTOM digivolution card (stack index 0).
        assert!(
            me.stack_bottom().map(String::as_str) == Some("EX11-027")
                || me.stack_bottom().map(String::as_str) == Some("T-MAQH"),
            "a link card was placed as the bottom digivolution card, stack = {:?}",
            me.stack()
        );
    }

    // A host with no [Maquinamon] in its text fails the [Link Condition] (so it is never offered
    // as a link host); one that has it passes.
    #[test]
    fn a_host_without_maquinamon_in_its_text_fails_the_link_condition() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let g = base();
        let reader = crate::sim::Reader::new(&g, &reg);
        // Maquinamon's own top card cannot link onto a host with no [Maquinamon] in its text.
        assert!(
            !reader.link_condition_ok(&"EX11-027".to_string(), 0, 1)
                || g.players[0].battle.is_empty(),
            "no field host present; the text condition would reject a plain host"
        );
        // Direct: link_req_ok against a plain host def fails the text condition.
        let lr = CARD.link.as_ref().expect("link box");
        assert!(
            !crate::sim::link_req_ok(lr, &crate::LiveCard::loose(&PLAIN)),
            "a host with no [Maquinamon] in its text fails the [Link Condition]"
        );
        assert!(
            crate::sim::link_req_ok(lr, &crate::LiveCard::loose(&MAQ_HOST)),
            "a host that has [Maquinamon] in its text passes"
        );
    }

    // The in-text line, actually taken: it is a claim about a real digivolution, so it is proved
    // by completing one. The source deliberately FAILS every printed requirement, so the line that
    // got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "マキナモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].hand = vec!["EX11-027".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.memory, 10,
            "the conditional line is free — memory untouched"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX11-027"),
            "digivolved onto the source"
        );
    }
}
