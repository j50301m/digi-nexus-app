//! BT24-079 Hadesmon（ハデスモン） — Digimon / Purple·White / Lv.6 / DP 12000 / play 12 / God/Appmon / God /
//!   [Transmutation].
//! Digivolve: 紫 Lv.5から4; 全 極から4 (rainbow circle; no color restriction).
//! [Special Digivolution Condition]
//!   [App Fusion] [Revivemon] & [Biomon]: Cost 0
//!   (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   ＜Overclock ([Appmon] Trait)＞ ＜Link +1＞
//!   [When Digivolving] You may play 1 level 4 or lower [System] or [Life] trait Digimon card
//!     from your trash without paying the cost. Then, you may link 1 [Appmon] trait Digimon card
//!     from your hand or this Digimon's digivolution cards to 1 of your Digimon without paying
//!     the cost.
//! [All Turns] [Once Per Turn] When other Digimon are deleted, you may activate 1 of this
//!   Digimon's [When Digivolving] effects.
//! Q&A: Q5659 — the linked card must itself HAVE a ＜Link＞ box.
//!   Q5660 — a 0-DP Digimon played by the first half is NOT deleted before the "then" half;
//!     the §17 rule check runs after the whole effect resolves.
//!
//! - Typed App form and attribute supply their printed traits.
//!
//! References: §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_079::ACTIVATE_GATE;
use crate::decision::prompt::catalog::bt24_079::LINK_CARD_PICK;
use crate::decision::prompt::catalog::bt24_079::LINK_HOST_PICK;
use crate::decision::prompt::catalog::bt24_079::PLAY_PICK;

/// "level 4 or lower [System] or [Life] trait Digimon card" — the free-play candidate.
fn system_or_life_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt24_079::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt24_079::TRAIT_EXACT_2.matches(&d))
}

/// "[Appmon] trait Digimon card" with a ＜Link＞ box (Q5659) — the link candidate.
fn appmon_digimon_with_link(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.link().is_some()
        && crate::card_query::catalog::bt24_079::TRAIT_EXACT_3.matches(&d)
}

/// `[When Digivolving]`: gated free play from the trash (step 1), then the gated free link (hand /
/// own digivolution cards) read on the board after the play (the continuation).
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // ── half 1: "You may play 1 level 4 or lower [System]/[Life] Digimon from your trash…" ──
    let play_cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(system_or_life_le4))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !play_cands.is_empty() {
        let opts: Vec<CardId> = play_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some((index, _)) = ctx
            .for_play(
                p,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| play_cands.get(j).cloned())
        {
            return Ok(Outcome::then_sequence(
                vec![Op::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    player: p,
                    zone: Zone::Trash,
                    index,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }],
                |ctx, _applied| link_one(ctx),
            ));
        }
    }
    // Nothing was played — the link half is the whole effect.
    link_one(ctx)
}

/// Half 2 — "Then, you may link 1 [Appmon] Digimon card from your hand or this Digimon's
/// digivolution cards to 1 of your Digimon…" — read on the board as it stands at this step
/// (§15-8-3-7): a Digimon the play half just put there is a live host like any other, and a play
/// that was blocked leaves no host behind.
fn link_one(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;

    let board_hosts: Vec<Iid> = ctx.all_digimons(Filter::your_digimon());
    // A candidate card needs ≥1 legal host: a live board host passing its [Link Condition].
    let card_has_host = |c: &CardId| board_hosts.iter().any(|h| ctx.link_condition_ok(c, p, h));
    let mut link_cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(appmon_digimon_with_link) && card_has_host(c) {
            link_cands.push((LinkCandidate::Hand(i), c.clone()));
        }
    }
    // Own digivolution cards — M19 `SourceStack { src, stack_idx }` links a card from THIS Digimon's
    // stack onto ANY of your Digimon ("to 1 of your Digimon"), so a card qualifies if it has ≥1 legal
    // host — the same rule as the hand source above.
    if let Some(me) = ctx.self_iid.clone()
        && let Some(inst) = ctx.game.instance(&me)
    {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if ctx.registry.get(c).is_some_and(appmon_digimon_with_link) && card_has_host(c) {
                link_cands.push((
                    LinkCandidate::SourceStack {
                        src: me.clone(),
                        stack_idx: si,
                    },
                    c.clone(),
                ));
            }
        }
    }
    if link_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let requests: Vec<_> = link_cands
        .iter()
        .map(|(source, _)| source.clone())
        .collect();
    let Some((position, source)) = ctx
        .choose_link_sources_prompt(ctx.self_iid.clone(), &requests, (0, 1), &LINK_CARD_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some((_, card)) = link_cands.get(position).cloned() else {
        return Ok(Outcome::Nothing);
    };

    // M19: every source (hand / SourceStack) links onto ANY of your Digimon passing the card's
    // [Link Condition].
    let valid_hosts: Vec<Iid> = board_hosts
        .iter()
        .filter(|&h| ctx.link_condition_ok(&card, p, h))
        .cloned()
        .collect();
    Ok(
        match ctx
            .pick_from_iids_prompt(valid_hosts, 1, 1, &LINK_HOST_PICK)?
            .first()
        {
            Some(host) => Outcome::Sequence(vec![Op::LinkCardWithPayment {
                host: host.clone(),
                source,
                payment: Payment::WithoutPaying, // 「コストを支払わずに」
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[All Turns][OPT]` when OTHER Digimon are deleted: you may activate 1 of this Digimon's
/// `[When Digivolving]` effects.
fn on_any_deletion(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&ACTIVATE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
        target_iid: me,
        invocation: EffectInvocation {
            as_this_effect: None,

            all_boxes: false,
            under_card: None,
            optional: false,
        },
        when: When::WhenDigivolving,
        include_under: false,
        only_bottom: false,
        only_top_under: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-079",
    name: "ハデスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::White],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 極, cost 4. Form is a trait.
        DigivolveReq {
            traits: &["極"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::TRANSMUTATION],
    attribute: Attribute::God,
    form: Form::AppGod,
    app_fusion: &[
        AppFusionReq {
            link_card: "バイオモン",
            from_name: "リバイブモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "リバイブモン",
            from_name: "バイオモン",
            cost: 0,
        },
    ],
    properties: &[
        Property::Overclock {
            trait_: "アプモン"
        },
        Property::LinkPlus(1),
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
                "[When Digivolving] You may play 1 level 4 or lower [System] or [Life] trait Digimon card from your trash without paying the cost. Then, you may link 1 [Appmon] trait Digimon card from your hand or this Digimon's digivolution cards to 1 of your Digimon without paying the cost.",
                "【進化時】自分のトラッシュから、特徴に「システム」/「ライフ」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。その後、自分の手札かこのデジモンの進化元から、特徴に「アプモン」を持つデジモンカード1枚を自分のデジモン1体にコストを支払わずにリンクできる。",
                "【進化時】從我方廢卡區中，1張擁有「系統」/「生活」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。之後，從我方手牌中或從此數碼寶貝的進化元中，1張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值即可與我方1隻數碼寶貝連線。",
                "【进化时】可以从我方的废弃区中，不支付费用登场1张拥有“系统”/“生活”特征且等级不高于Lv.4的数码宝贝卡牌。此后，可以从我方手牌中或此数码宝贝的进化源中，不支付费用将1张拥有“应用兽”特征的数码宝贝卡牌与我方1只数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When other Digimon are deleted, you may activate 1 of this Digimon's [When Digivolving] effects.",
                "【お互いのターン】[ターンに1回]他のデジモンが消滅したとき、このデジモンの【進化時】効果1つを発揮できる。",
                "【雙方回合】［每回合1次］其他數碼寶貝消滅時，可以發揮此數碼寶貝1項【進化時】的效果。",
                "【双方的回合】[每回合1次]当其它的数码宝贝被消灭时，可以发动此数码宝贝的1个【进化时】效果。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_any_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 [System] Digimon that is ALSO an [Appmon] link host candidate.
    static SYS4: CardDef = CardDef {
        number: "T-SYS4",
        name: "System4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        attribute: Attribute::System,
        ..CardDef::EMPTY
    };
    // An [Appmon] link card whose ＜Link＞ requires an [Appmon]-trait host.
    static APPLINK: CardDef = CardDef {
        number: "T-APPL",
        name: "AppLinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static P5: CardDef = CardDef {
        number: "T-P5",
        name: "Purple5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Overclock {
            trait_: "アプモン"
        }));
        assert!(CARD.properties.contains(&Property::LinkPlus(1)));
        assert_eq!(
            CARD.app_fusion.len(),
            2,
            "2 named materials = 2 ordered pairs"
        );
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "includes the printed rainbow form route"
        );
        assert!(CARD.digivolve[0].colors == [Color::Purple] && CARD.digivolve[0].cost == 4);
        assert!(
            test_base_traits(&CARD).any(|t| t == "アプモン"),
            "the form cell's second word is a trait"
        );
    }

    // [When Digivolving]: play the [System] Lv.4 from the trash, THEN link the hand [Appmon]
    // card onto the JUST-PLAYED Digimon (a live host on the post-play board).
    #[test]
    fn when_digivolving_plays_then_links_onto_played() {
        let reg = Registry::new(vec![&CARD, &SYS4, &APPLINK, &P5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-P5"])); // the digivolve source (NOT [Appmon])
        g.players[0].hand = vec!["BT24-079".into(), "T-APPL".into()];
        g.players[0].trash = vec!["T-SYS4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Hosts: Hadesmon itself ([Appmon] via traits) + the just-played Digimon.
                    // Pick the played one (not iid 1).
                    let played = *options.iter().find(|&&h| h != 1).expect("played host");
                    e.answer_choice(Answer::Iids(vec![played]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-SYS4"))
            .expect("the [System] Lv.4 was played from the trash");
        assert!(
            played.links().iter().any(|l| l == "T-APPL"),
            "the [Appmon] card linked onto the JUST-PLAYED Digimon"
        );
        assert_eq!(
            c.memory,
            8 - 4,
            "digivolve cost only — play and link were free"
        );
    }

    // The step-1 play is BLOCKED (an effect-driven Digimon play is locked for this
    // player), so no new Digimon reaches the board. The continuation reads the real board: the
    // link host pool is Hadesmon alone — no phantom "the iid the play would have created".
    #[test]
    fn blocked_play_offers_no_phantom_link_host() {
        let reg = Registry::new(vec![&CARD, &SYS4, &APPLINK, &P5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 20;
        g.cant_play_digimon_by_effect = Some(0);
        g.players[0].battle.push(inst(1, &["T-P5"]));
        g.players[0].hand = vec!["BT24-079".into(), "T-APPL".into()];
        g.players[0].trash = vec!["T-SYS4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut host_options = None;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    host_options = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-SYS4"),
            "the play was blocked — the [System] Lv.4 stayed in the trash"
        );
        // A single real host auto-resolves; if the pick was asked, it offered only Hadesmon.
        if let Some(opts) = host_options {
            assert_eq!(opts, vec![1], "no phantom host for the blocked play");
        }
        let hades = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("hadesmon");
        assert!(
            hades.links().iter().any(|l| l == "T-APPL"),
            "the [Appmon] card linked onto the only real host, Hadesmon"
        );
        assert_eq!(c.players[0].battle.len(), 1, "no new instance appeared");
    }

    // [All Turns][OPT]: another Digimon's deletion lets Hadesmon re-fire its [When Digivolving]
    // box (here: replay the [System] Lv.4 from the trash).
    #[test]
    fn on_any_deletion_reactivates_when_digivolving() {
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SYS4, &APPLINK, &P5, &FILLER, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — [All Turns]
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-079"]));
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[0].battle[1].suspended = true; // the opponent's attack target
        g.players[0].trash = vec!["T-SYS4".into()];
        g.players[1].battle.push(inst(10, &["T-BIG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SYS4")),
            "the re-fired [When Digivolving] played the [System] Lv.4 from the trash"
        );
    }
}
