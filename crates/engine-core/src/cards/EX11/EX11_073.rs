//! EX11-073 ExMaquinamon（エクスマキナモン） — Digimon / Green·Black / Lv.7 / DP 15000 / play cost 15 / Mega / Data /
//!   [Unique]/[LIBERATOR].
//! Digivolve: Green·Black Lv.6: Cost 5 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [DNA Digivolve] Green Lv.6 + black Lv.6: Cost 0 (stack the 2 specified Digimon and digivolve
//!     unsuspended).
//! [Effect]
//!   ＜Security A. +1＞ ＜Blocker＞ ＜Link +2＞
//!   [When Digivolving] If DNA digivolving, you may link up to 3 [Maquinamon] from your hand, trash or
//!     this Digimon's digivolution cards to this Digimon without paying the cost.
//!   [End of Opponent's Turn] [Once Per Turn] For each of this Digimon's link cards, trash your
//!     opponent's top security card and return 1 of their Digimon to the bottom of the deck.
//! [Inherited] (none — a Lv.7 Mega prints no inherited box) / [Security] (none)
//! Q&A:
//!   Q5945 — if a Digimon carrying a LINK card would DNA digivolve into this card, that link card is
//!     trashed immediately before the source is stacked as a digivolution card.
//!   Q5946 — a card PLACED under this Digimon (a digivolution card) is NOT a link card; only cards
//!     plugged in sideways by a ＜Link＞ count (`Instance::links`, the loop below).
//!   Q5947 — a "for each XX, [action 1] and [action 2]" effect performs ALL of [action 1] first, THEN
//!     ALL of [action 2]: for N link cards, trash N security cards THEN return N Digimon. The op list
//!     is grouped accordingly (N `TrashSecurityTop` then N `ReturnToDeckBottom`).
//!
//! - digivolve: printed Green·Black Lv.6 line = §4-24 two single-colour OR lines. `dna:` = the
//!   [DNA Digivolve] Green Lv.6 + black Lv.6 cost 0 (the ST12-15 `DnaReq`/`DnaSourceSpec` idiom).
//!
//! References: §8-2.

use crate::card_query::catalog::ex11_073 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_073::LINK_PICK;
use crate::decision::prompt::catalog::ex11_073::RETURN_PICK;

/// A [Maquinamon] — a card whose name CONTAINS "マキナモン" (the bracket NAME reference; the
/// Maquinamon-line members Maquinamon / ExMaquinamon).
fn is_maquinamon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_MAQUINAMON.matches(&d)
}

/// `[When Digivolving]`: if DNA digivolving, link up to 3 [Maquinamon] from hand / trash / this
/// Digimon's digivolution cards to this Digimon for free.
fn dna_link_maquinamon(ctx: &Ctx) -> RunResult {
    // "If DNA digivolving" — the §8-2 DNA flag on the digivolve event.
    if !matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;

    // Candidate [Maquinamon] sources — each kept only if it passes THIS host's ＜Link＞ condition
    // (Q4581/Q5396: only a card that itself HAS ＜Link＞ can be linked; `link_condition_ok` re-checks).
    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(is_maquinamon) && ctx.link_condition_ok(c, p, &me) {
            cands.push((LinkCandidate::Hand(i), c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(is_maquinamon) && ctx.link_condition_ok(c, p, &me) {
            cands.push((LinkCandidate::Trash(i), c.clone()));
        }
    }
    // "this Digimon's digivolution cards" — own stack, below the top (the current face never links).
    if let Some(inst) = ctx.game.instance(&me) {
        for (si, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            let card = source_id.to_string();
            if is_maquinamon(d) && ctx.link_condition_ok(&card, p, &me) {
                cands.push((LinkCandidate::OwnStack(si), card));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let requests: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
    let picked = ctx.choose_link_sources_prompt(
        Some(me.clone()),
        &requests,
        (0, 3.min(cands.len()) as u8),
        &LINK_PICK,
    )?;
    let mut placements = Vec::new();
    for (_, source) in picked {
        let placement = match source {
            LinkCardSource::Hand(index) => LinkPlacement::Hand {
                host: me.clone(),
                index,
            },
            LinkCardSource::Trash(index) => LinkPlacement::Trash {
                host: me.clone(),
                index,
            },
            LinkCardSource::OwnStack(card) => LinkPlacement::Digivolution {
                host: me.clone(),
                card,
            },
            _ => continue,
        };
        placements.push(placement);
    }
    let ops = Simultaneous::LinkWithoutPaying { placements }.into_ops();
    if ops.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(ops))
}

/// `[End of Opponent's Turn][Once Per Turn]`: for each of this Digimon's link cards, trash the
/// opponent's top security card AND return 1 of their Digimon to the deck bottom (Q5947 grouping:
/// all trashes first, then all returns).
fn end_opp_turn_per_link(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "for each of THIS Digimon's LINK cards" (Q5946 — genuine link cards only, `Instance::links`).
    let link_count = ctx.game.instance(&me).map_or(0, |i| i.link_len());
    if link_count == 0 {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    let ops = vec![Op::TrashSecurityTop {
        player: opp,
        n: u8::try_from(link_count).unwrap_or(u8::MAX),
    }];
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        let mut returns: Vec<Op> = Vec::new();
        let mut chosen: Vec<Iid> = Vec::new();
        let mut batch_targets = Vec::new();
        for _ in 0..link_count {
            let pool: Vec<Iid> = ctx
                .all_digimons(Filter::opponent_digimon())
                .into_iter()
                .filter(|iid| !chosen.contains(iid))
                .collect();
            if pool.is_empty() {
                break;
            }
            let Some(iid) = ctx
                .pick_from_iids_prompt(pool, 1, 1, &RETURN_PICK)?
                .first()
                .cloned()
            else {
                break;
            };
            chosen.push(iid.clone());
            batch_targets.push(iid);
        }
        returns.extend(
            Simultaneous::ReturnToDeck {
                targets: batch_targets,
                top: false,
            }
            .into_ops(),
        );
        Ok(ops_or_nothing(returns))
    }))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-073",
    name: "エクスマキナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        // §4-24: the printed Green·Black Lv.6 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: Some(Color::Black),
            level: Some(6),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::UNIQUE, crate::TypeTrait::LIBERATOR],
    properties: &[
        Property::SecurityAttack(1),
        Property::Blocker,
        Property::LinkPlus(2),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If DNA digivolving, you may link up to 3 [Maquinamon] from your hand, trash or this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【進化時】ジョグレス進化していたなら、自分の手札/トラッシュかこのデジモンの進化元から、「マキナモン」3枚までをこのデジモンにコストを支払わずにリンクできる。",
                "【進化時】若進行合體進化，從我方手牌/廢卡區中或從此數碼寶貝的進化元中，至多3張「瑪奇納獸」不需耗費消耗值即可與此數碼寶貝連線。",
                "【进化时】若进行了合步进化，则可以从我方手牌/废弃区中或此数码宝贝的进化源中，不支付费用将最多3张“玛机那兽”与此数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent's Turn] [Once Per Turn]",
                "【相手のターン終了時】[ターンに1回]",
                "【對方回合結束時】［每回合1次］",
                "【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Opponent's Turn] [Once Per Turn] For each of this Digimon's link cards, trash your opponent's top security card and return 1 of their Digimon to the bottom of the deck.",
                "【相手のターン終了時】[ターンに1回]このデジモンのリンクカード1枚ごとに、相手のセキュリティを上から1枚破棄し、相手のデジモン1体をデッキの下に戻す。",
                "【對方回合結束時】［每回合1次］此數碼寶貝每有1張連線卡片，從對方安全區最上面廢除1張卡片、將對方1隻數碼寶貝放回卡組下面。",
                "【对方的回合结束时】[每回合1次]此数码宝贝每有1张链接卡牌，丢弃对方安防区最上方的1张卡牌，并将对方的1只数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dna_link_maquinamon(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_opp_turn_per_link(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.6 DNA source.
    static GREEN6: CardDef = CardDef {
        number: "T-G6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A black Lv.6 DNA source.
    static BLACK6: CardDef = CardDef {
        number: "T-B6",
        name: "Black6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A [Maquinamon] with a ＜Link＞ box (so `link_condition_ok` passes — its name contains
    // "マキナモン", and any card with a name-gated [Link Condition] like Maquinamon's admits it).
    static MAQ: CardDef = CardDef {
        number: "T-MAQ",
        name: "マキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    // An opponent Digimon (security-trash + return target).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // [DNA Digivolve] Green Lv.6 + black Lv.6: cost 0 → stack the two sources and digivolve; then the
    // [When Digivolving] DNA gate lets us link a [Maquinamon] from hand for free.
    #[test]
    fn dna_digivolve_then_links_maquinamon_from_hand() {
        let reg = Registry::new(vec![&CARD, &GREEN6, &BLACK6, &MAQ]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-G6"], &[])); // green Lv.6 source
        g.players[0].battle.push(inst(2, &["T-B6"], &[])); // black Lv.6 source
        g.players[0].hand = vec!["EX11-073".into(), "T-MAQ".into()];
        g.players[0].deck = vec!["T-G6".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The up-to-3 link pick: choose the sole hand [Maquinamon] (option index 0).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // ExMaquinamon (one of the sources' iid becomes its host) now carries a Maquinamon link card.
        let ex = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX11-073"))
            .expect("ExMaquinamon on the field");
        assert!(
            ex.links().iter().any(|l| l == "T-MAQ"),
            "a [Maquinamon] was linked from hand for free, got links {:?}",
            ex.links()
        );
        assert_eq!(c.memory, 10, "DNA cost 0 — nothing paid");
    }

    // A NON-DNA digivolve (normal Green·Black Lv.6 line) does NOT trigger the [When Digivolving] link
    // add (the box is gated on "if DNA digivolving").
    #[test]
    fn normal_digivolve_does_not_link() {
        let reg = Registry::new(vec![&CARD, &MAQ, &GREEN6]);
        let mut g = base();
        // A Lv.6 green host to normal-digivolve ExMaquinamon onto (Green·Black Lv.6 line, green half).
        g.players[0].battle.push(inst(1, &["T-G6"], &[]));
        g.players[0].hand = vec!["EX11-073".into(), "T-MAQ".into()];
        g.players[0].deck = vec!["T-G6".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let ex = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX11-073"))
            .expect("ExMaquinamon on the field");
        assert!(
            ex.links().is_empty(),
            "no link add on a non-DNA digivolve, got {:?}",
            ex.links()
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MAQ"),
            "the Maquinamon stayed in hand"
        );
    }

    // [End of Opponent's Turn] (effect index 1) end-to-end: the opponent ends their turn and the two
    // link cards really cost them 2 security cards and 2 Digimon.
    #[test]
    fn end_of_opponent_turn_end_to_end_per_link() {
        let reg = Registry::new(vec![&CARD, &MAQ, &OPP]);
        let mut g = base();
        g.turn = 1; // the opponent's turn — it is theirs to end
        g.turn_count = 6;
        g.memory = -3; // P0-VIEW axis: player 1 acts → negative
        g.players[0]
            .battle
            .push(inst(1, &["EX11-073"], &["T-MAQ", "T-MAQ"]));
        g.players[0].deck = vec!["T-OPP".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        g.players[1].battle.push(inst(11, &["T-OPP"], &[]));
        g.players[1].security = vec![
            SecCard::down("T-OPP".into()),
            SecCard::down("T-OPP".into()),
            SecCard::down("T-OPP".into()),
        ];
        g.players[1].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Pass,
            &[Answer::Iids(vec![10]), Answer::Iids(vec![11])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "1 security card trashed per link card (2 of 3 gone)"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both opponent Digimon left the battle area"
        );
        assert_eq!(
            c.players[1].deck.len(),
            3 + 2,
            "…to the bottom of their deck"
        );
        assert_eq!(c.turn, 0, "the turn really did change hands");
    }

    // [End of Opponent's Turn]: for each of this Digimon's 2 link cards, trash 2 opponent security
    // cards THEN return 2 of their Digimon to the deck bottom (Q5947 grouping).
    #[test]
    fn end_opp_turn_trashes_security_and_returns_per_link() {
        let reg = Registry::new(vec![&CARD, &MAQ, &OPP]);
        let mut g = base();
        // ExMaquinamon with 2 link cards.
        g.players[0]
            .battle
            .push(inst(1, &["EX11-073"], &["T-MAQ", "T-MAQ"]));
        // Two opponent Digimon (return candidates).
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        g.players[1].battle.push(inst(11, &["T-OPP"], &[]));
        let answers = [Answer::Iids(vec![10]), Answer::Iids(vec![11])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-073".into()),
            0,
            crate::LiveEvent::OpponentTurnEnded,
            When::EndOfOpponentTurn,
            None,
            None,
            None,
            &answers,
            0,
        );
        match end_opp_turn_per_link(&ctx).expect("no pause") {
            crate::OutcomeData::ThenSequence { ops, .. } => {
                assert!(matches!(
                    ops.as_slice(),
                    [crate::OpData::TrashSecurityTop { n: 2, .. }]
                ));
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::ReturnToDeckBottom { .. })),
                    "returns belong to the fresh post-security continuation, got {ops:?}"
                );
            }
            other => panic!("expected security-trash Then, got {other:?}"),
        }
    }

    // No link cards → the [End of Opponent's Turn] box does nothing (for-each over 0).
    #[test]
    fn no_link_cards_no_end_of_turn_effect() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-073"], &[])); // no links
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-073".into()),
            0,
            crate::LiveEvent::OpponentTurnEnded,
            When::EndOfOpponentTurn,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            matches!(
                end_opp_turn_per_link(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no link cards → no security trash / return"
        );
    }
}
