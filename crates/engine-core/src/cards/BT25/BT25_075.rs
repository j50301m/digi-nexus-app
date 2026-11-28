//! BT25-075 Vulcanusmon. Q6371: each chosen card must have a Link box.
//! Q5628: repeat De-Digivolve 1 separately for each current link card.
//! Q6372: its own linking can trigger the attack effect.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_075::HOST_PICK;
use crate::decision::prompt::catalog::bt25_075::LINK_PICK;

/// `When::WouldBePlayed` self window: fewer friendly Digimon than the opponent → cost − 5.
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != "BT25-075" {
        return Ok(Outcome::Nothing);
    }
    let yours = ctx.all_digimons(Filter::your_digimon()).len();
    let theirs = ctx.all_digimons(Filter::opponent_digimon()).len();
    if yours >= theirs {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

/// `[On Play]`/`[When Digivolving]`: link up to 2 hand/trash cards free, then ＜De-Digivolve＞
/// every opponent Digimon by the total link-card count.
fn link_two_then_dedigivolve_all(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;

    let your_digimon = ctx.all_digimons(Filter::your_digimon());
    // Candidates: hand ∪ trash cards with a ＜Link＞ box (Q6371) accepted by ≥1 friendly host.
    let mut cands: Vec<(LinkCardSource, CardId, Vec<Iid>)> = Vec::new();
    {
        for (zone, list) in [(0u8, ctx.game.own_hand()), (1u8, ctx.game.trash(p))] {
            for (i, c) in list.iter().enumerate() {
                let hosts: Vec<Iid> = your_digimon
                    .iter()
                    .filter(|&h| ctx.link_condition_ok(c, p, h))
                    .cloned()
                    .collect();
                if !hosts.is_empty() {
                    let source = if zone == 0 {
                        LinkCardSource::Hand(i)
                    } else {
                        LinkCardSource::Trash(i)
                    };
                    cands.push((source, c.clone(), hosts));
                }
            }
        }
    }
    let mut placements = Vec::new();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c, _)| c.clone()).collect();
        let zones: Vec<CardZone> = cands
            .iter()
            .map(|(source, _, _)| match source {
                LinkCardSource::Hand(_) => CardZone::Hand,
                LinkCardSource::Trash(_) => CardZone::Trash,
                // Not in this card's pool; explicit so a future source can't silently mislabel.
                LinkCardSource::OwnStack(_) | LinkCardSource::SourceStack { .. } => CardZone::Under,
                LinkCardSource::Battle { .. } => CardZone::Battle,
            })
            .collect();
        let max = cands.len().min(2) as u8;
        let picked = ctx.pick_from_cards_zoned_prompt(opts, zones, 0, max, &LINK_PICK)?;
        let mut links: Vec<(LinkCardSource, Iid)> = Vec::new();
        for &pos in &picked {
            let Some((source, _, hosts)) = cands.get(pos) else {
                continue;
            };
            if let Some(host) = ctx
                .pick_from_iids_prompt(hosts.clone(), 1, 1, &HOST_PICK)?
                .first()
                .cloned()
            {
                links.push((source.clone(), host));
            }
        }
        for (source, host) in links {
            let placement = match source {
                LinkCardSource::Hand(index) => LinkPlacement::Hand { host, index },
                LinkCardSource::Trash(index) => LinkPlacement::Trash { host, index },
                LinkCardSource::OwnStack(card) => LinkPlacement::Digivolution { host, card },
                _ => continue,
            };
            placements.push(placement);
        }
    }
    // "Then, for each of your link cards, …" — counted on the board the links left (Q1494), not
    // on a predicted total.
    let ops = Simultaneous::LinkWithoutPaying { placements }.into_ops();
    if ops.is_empty() {
        return Ok(ops_or_nothing(dedigivolve_per_link_card(ctx)));
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        Ok(ops_or_nothing(dedigivolve_per_link_card(ctx)))
    }))
}

/// "for each of your link cards, ＜De-Digivolve 1＞ all of your opponent's Digimon" — Q5628: N
/// INDEPENDENT ＜De-Digivolve 1＞ activations per target, never one ＜De-Digivolve N＞ (§16-12).
fn dedigivolve_per_link_card(ctx: &Ctx) -> Vec<Op> {
    let count: usize = ctx
        .game
        .battle(ctx.controller)
        .map(|i| i.link_len())
        .sum::<usize>()
        .min(u8::MAX as usize);
    let mut ops = Vec::new();
    let targets = ctx.all_digimons(Filter::opponent_digimon());
    // §16-12: repeat the keyword, with all recipients sharing each activation.
    for _ in 0..count {
        ops.extend(
            Simultaneous::DeDigivolve {
                targets: targets.clone(),
                max: 1,
            }
            .into_ops(),
        );
    }
    ops
}

/// `[All Turns]` grant target: a [TS] trait recipient (Vulcanusmon itself included).
fn ts_trait(d: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt25_075::TRAIT_EXACT_1.matches(&d)
}
use crate::decision::prompt::catalog::bt25_075::ATTACK_GATE;
use crate::decision::prompt::catalog::bt25_075::ATTACK_PICK;

/// `[Your Turn]` `When::AnyLinked`: the just-linked Digimon may attack (Q6372 — self included).
fn when_your_digimon_linked_may_attack(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Linked { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let mut hosts: Vec<_> = members
        .iter()
        .filter(|m| {
            m.owner == ctx.controller && ctx.can_effect_attack(&m.host, OptionalAttackScope::Any)
        })
        .map(|m| m.host.clone())
        .collect();
    hosts = hosts.into_iter().fold(Vec::new(), |mut unique, iid| {
        if !unique.contains(&iid) {
            unique.push(iid);
        }
        unique
    });
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    if let [host] = hosts.as_slice() {
        return Ok(Outcome::Sequence(vec![Op::EndOfTurnAttack {
            attacker: host.clone(),
            suspend: true,
        }]));
    }
    ctx.activate_selection(&ATTACK_GATE, |ctx| {
        let Some(host) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &ATTACK_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EndOfTurnAttack {
            attacker: host,
            suspend: true,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-075",
    name: "ウルカヌスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24: the printed Black·Red line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may link up to 2 cards from your hand or trash to any of your Digimon without paying the cost. Then, for each of your link cards, ＜De-Digivolve 1＞ all of your opponent's Digimon.",
                "【登場時】【進化時】自分の手札/トラッシュのカード2枚までを自分のデジモンにコストを支払わずリンクできる。その後、自分のリンクカード1枚ごとに、相手のデジモン全てを≪退化1≫。",
                "【登場時】【進化時】至多2張我方手牌/廢卡區中的卡片不需耗費消耗值即可與我方數碼寶貝連線。之後，我方每有1張連線卡片，將對方全數數碼寶貝《退化1》。",
                "【登场时】【进化时】可以不支付费用将我方手牌/废弃区中的最多2张卡牌与我方数码宝贝链接。此后，我方每有1张链接卡牌，将对方所有的数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your Digimon get linked, one of them may attack.",
                "【自分のターン】自分のデジモンがリンクしたとき、そのデジモンでアタックできる。",
                "【我方回合】我方數碼寶貝連線時，可以使用該數碼寶貝進行攻擊。",
                "【我方的回合】当我方的数码宝贝进行链接时，可以用该数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if you have fewer Digimon than your opponent, reduce the cost by 5.",
                "このカードが登場するとき、自分のデジモン体数が相手より少ないなら、支払うコスト-5。",
                "這張卡片登場時，若我方數碼寶貝的數量比對方少，耗費的消耗值-5。",
                "当此卡牌将要登场时，若我方数码宝贝的只数少于对方数码宝贝的只数，则需支付的费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_two_then_dedigivolve_all(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_two_then_dedigivolve_all(ctx),
            },
        ),
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0, // no [Once Per Turn] printed — every link fires it
                condition: None,
                run: |ctx| when_your_digimon_linked_may_attack(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(ts_trait),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Rush),
                Modifier::Keyword(Property::LinkPlus(1)),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A linkable card: ＜Link＞ cost 1, no condition (any host qualifies).
    static LINKME: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 1,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 1000,
        ..CardDef::EMPTY
    };
    // A card WITHOUT a ＜Link＞ box — Q6371: never a candidate.
    static NOLINK: CardDef = CardDef {
        number: "T-NOLNK",
        name: "Nolinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A friendly [TS] host (receives the ＜Rush＞/＜Link +1＞ grant).
    static TSHOST: CardDef = CardDef {
        number: "T-TSH",
        name: "Tshostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static L5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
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
        g.memory = 14;
        g.next_iid = 40;
        g
    }

    // WouldBePlayed: 1 friendly vs 2 opponent Digimon → 12 − 5 = 7 paid. The on-play then links
    // 2 cards (hand + trash) free and ＜De-Digivolve 2＞ hits every opponent Digimon.
    #[test]
    fn reduced_play_links_two_free_and_dedigivolves_all() {
        let reg = Registry::new(vec![&CARD, &LINKME, &NOLINK, &TSHOST, &L3, &L4, &L5, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-TSH"], &[]));
        g.players[0].hand = vec!["BT25-075".into(), "T-LINK".into(), "T-NOLNK".into()];
        g.players[0].trash = vec!["T-LINK".into()];
        // Two opponent stacks: Lv.3<Lv.4<Lv.5 (2 dvc) and a bare Lv.3.
        g.players[1]
            .battle
            .push(inst(10, &["T-L3", "T-L4", "T-L5"], &[]));
        g.players[1].battle.push(inst(11, &["T-L3"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    // Q6371: the no-＜Link＞ card is not offered; hand + trash copies are.
                    assert_eq!(options, vec!["T-LINK".to_string(), "T-LINK".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&1), "the friendly host is offered");
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // decline attacks
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 14 - 7, "fewer Digimon → 12 reduced by 5");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.links().len(),
            2,
            "both cards linked (granted ＜Link +1＞ holds the 2nd)"
        );
        // De-Digivolve 2: the 3-card stack loses its top 2 (down to the Lv.3 base); the bare
        // Lv.3 is already at the floor.
        let s10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("10");
        assert_eq!(
            s10.stack().len(),
            1,
            "＜De-Digivolve 2＞ stripped both digivolutions"
        );
        assert_eq!(s10.stack_top().map(String::as_str), Some("T-L3"));
        let s11 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("11");
        assert_eq!(
            s11.stack().len(),
            1,
            "the bare Lv.3 is untouched (§16-12 floor)"
        );
    }

    // "for each of your link cards" counts the links the board really has (Q1494): step 1 is the
    // link alone, and the ＜De-Digivolve＞s come from the continuation's own count.
    #[test]
    fn the_dedigivolve_count_is_read_after_the_links() {
        let reg = Registry::new(vec![&CARD, &LINKME, &TSHOST, &L3, &L4, &L5, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-TSH"], &[])); // host, no links yet
        g.players[0].hand = vec!["T-LINK".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-L3", "T-L4", "T-L5"], &[]));
        let answers = [Answer::Indices(vec![0]), Answer::Iids(vec![1])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(2),
            Some("BT25-075".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 2 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            link_two_then_dedigivolve_all(&ctx).expect("no pause")
        else {
            panic!("expected the two-step link-then-dedigivolve shape");
        };
        assert!(
            matches!(ops.as_slice(), [crate::OpData::Simultaneous(crate::SimultaneousData::LinkWithoutPaying { placements })] if placements.len() == 1),
            "step 1 is the link alone, got {ops:?}"
        );
        // The Ctx board still shows zero link cards, so the continuation asks for zero peels —
        // the predicted "current + newly picked" would have asked for one.
        assert!(matches!(
            then(
                &ctx,
                &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
            )
            .expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // [When Digivolving] (effect index 2): digivolving into Vulcanusmon also links 2 cards free
    // and ＜De-Digivolve＞s the opponents.
    #[test]
    fn when_digivolving_links_two_free_and_dedigivolves_all() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD, &SRC5, &LINKME, &NOLINK, &TSHOST, &L3, &L4, &L5, &FILL,
        ]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"], &[]));
        g.players[0].battle.push(inst(2, &["T-TSH"], &[]));
        g.players[0].hand = vec!["BT25-075".into(), "T-LINK".into(), "T-NOLNK".into()];
        g.players[0].trash = vec!["T-LINK".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-L3", "T-L4", "T-L5"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&2), "the friendly host is offered");
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // decline attacks
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.links().len(),
            2,
            "both cards linked (granted ＜Link +1＞ holds the 2nd)"
        );
        let s10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("10");
        assert_eq!(
            s10.stack().len(),
            1,
            "＜De-Digivolve 2＞ stripped both digivolutions"
        );
    }

    // The [All Turns] grant: friendly [TS] Digimon (and Vulcanusmon itself) gain ＜Rush＞; a
    // non-[TS] friendly and opponent Digimon get nothing.
    #[test]
    fn grants_rush_to_your_ts_digimon_only() {
        let reg = Registry::new(vec![&CARD, &TSHOST, &L4, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-075"], &[]));
        g.players[0].battle.push(inst(2, &["T-TSH"], &[]));
        g.players[0].battle.push(inst(3, &["T-L4"], &[]));
        g.players[1].battle.push(inst(10, &["T-TSH"], &[]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "self is [TS]"
        );
        assert!(crate::has_keyword(&g, &reg, 2, Property::Rush));
        assert!(!crate::has_keyword(&g, &reg, 3, Property::Rush), "not [TS]");
        assert!(
            !crate::has_keyword(&g, &reg, 10, Property::Rush),
            "opponent [TS] gets nothing"
        );
    }

    // C3/Q6370: the granted ＜Link +1＞ raises the [TS] host's `link_limit` to 2 — an
    // action-linked 2nd card is NOT trimmed while Vulcanusmon stands.
    #[test]
    fn granted_link_plus_raises_the_ts_hosts_limit() {
        let reg = Registry::new(vec![&CARD, &LINKME, &TSHOST, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-075"], &[]));
        g.players[0].battle.push(inst(2, &["T-TSH"], &["T-LINK"]));
        g.players[0].hand = vec!["T-LINK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 2,
        });
        // The [Your Turn] AnyLinked box offers the just-linked host an attack — decline.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.links().len(),
            2,
            "granted ＜Link +1＞ raised the limit — no §17 trim"
        );
    }

    // [Your Turn] AnyLinked (Q6372-family): linking to a plain host offers THAT host an attack;
    // taking "player" checks the opponent's security.
    #[test]
    fn linked_digimon_may_attack() {
        let reg = Registry::new(vec![&CARD, &LINKME, &L5, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-075"], &[]));
        g.players[0].battle.push(inst(2, &["T-L5"], &[]));
        g.players[0].hand = vec!["T-LINK".into()];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 2,
        });
        let mut saw_offer = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    assert_eq!(labels.first().map(|l| l.en.as_ref()), Some("decline"));
                    assert!(labels.iter().any(|l| l.en == "player"));
                    saw_offer = true;
                    e.answer_choice(Answer::Number(1)) // attack the player
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_offer, "the just-linked Digimon was offered an attack");
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            0,
            "the attack checked the opponent's security"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the attacker suspended on declare"
        );
    }

    #[test]
    fn static_shape() {
        let matches_field = |def: &'static CardDef| {
            let registry = Registry::new(vec![def]);
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(Instance::new(1, vec![def.number.to_owned()]));
            let field = FieldCard::at(&game, &registry, 1).expect("field instance");
            ts_trait(&field)
        };

        assert_eq!(CARD.digivolve.len(), 3);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(5) && r.cost == 3)
        );
        // The `Scope` predicate now takes the recipient's live view; a bare
        // `CardDef` reaches it through the loose carrier (a card with no instance behind it).
        assert!(matches_field(&TSHOST));
        assert!(!matches_field(&L4));
    }
}
