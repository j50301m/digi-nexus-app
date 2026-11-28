//! AD1-005 Gaiamon ACE（ガイアモンACE） — Digimon / Red·White / Lv.6 / DP 12000 / play 7 / God/Appmon / God /
//!   [Creation].
//! Digivolve: 赤 Lv.5から4; 全 極から4 (rainbow circle; no color restriction).
//! [Special Digivolution Condition]
//!   [App Fusion] [Globemon] & [Charismon]: Cost 0
//!   If 2 such cards are linked together, stack the link card on top and digivolve.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without
//!     paying the cost.)
//!   ＜Security A. +1＞ ＜Blocker＞ ＜Link +1＞
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may link up to 2 [Social],
//!     [Navi] or [Tool] trait cards from your hand or this Digimon's digivolution cards to this
//!     Digimon without paying the cost. Then, you may delete 1 of your opponent's Digimon with as
//!     much or less DP as this Digimon.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area
//!   other than those, lose 4 memory.)
//! [Inherited] (none) / [Security] (none)
//! Q&A:
//!   Q6056: only a card with a [Link Requirement] box can be linked.
//!   Q6057: one activation may link a hand card and a digivolution card together.
//!   Q6058: the linked cards' [When Linking] effects resolve after the "Then" part.
//!
//! - `[App Fusion] [Globemon] & [Charismon]: Cost 0` (2 named materials) = both ordered
//!   {from,link} pairs (Q4527, the BT21-101/023 idiom).
//!
//! References: Q4085, §15-14-1, §15-8-3, §2-3-1-4, §4-9-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_005::DELETE_PICK;
use crate::decision::prompt::catalog::ad1_005::LINK_PICK;

/// "[Social], [Navi] or [Tool] trait card" — the link-effect source filter.
fn social_navi_tool(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ad1_005::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ad1_005::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::ad1_005::TRAIT_EXACT_3.matches(&d)
}

/// `{Hand}[Counter]` ＜Blast Digivolve＞: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("AD1-005");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// The union main box: free-link up to 2 [Social]/[Navi]/[Tool] cards onto SELF (hand and/or own
/// digivolution cards, Q6057), then the optional ≤-DP delete.
fn main_box(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;

    // Source candidates. Q6056: `link_condition_ok` is fail-closed on cards without a
    // [Link Requirement] box and re-checks the §10-1 [Link Condition] against THIS Digimon.
    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(social_navi_tool) && ctx.link_condition_ok(c, p, &me)
            {
                cands.push((LinkCandidate::Hand(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&me) {
        for (si, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            let card = source_id.to_string();
            if social_navi_tool(d) && ctx.link_condition_ok(&card, p, &me) {
                cands.push((LinkCandidate::OwnStack(si), card));
            }
        }
    }
    let requests: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
    let picked = ctx.choose_link_sources_prompt(Some(me.clone()), &requests, (0, 2), &LINK_PICK)?;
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
    // The links land first, so the then-part runs on the board they left.
    let ops = Simultaneous::LinkWithoutPaying { placements }.into_ops();
    if ops.is_empty() {
        return then_delete_up_to_own_dp(ctx, me);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        then_delete_up_to_own_dp(ctx, me)
    }))
}

/// "Then, you may delete 1 of your opponent's Digimon with as much or less DP as this Digimon."
/// A single optional: labeled gate, then the mandatory pick (ST17-09 order). Q4085 (RB1-010, same
/// wording): a DP+ the first clause just added is already in force when the threshold is read, so
/// this reads the post-link DP.
fn then_delete_up_to_own_dp(ctx: &Ctx, me: Iid) -> RunResult {
    let filter = Filter::opponent_digimon().max_dp(ctx.dp(&me));
    if ctx.all_digimons(filter.clone()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(filter, true, &DELETE_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "AD1-005",
    name: "ガイアモンACE",
    also_named: &["ガイアモン"],
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::White],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::CREATION],
    attribute: Attribute::God,
    form: Form::AppGod,
    app_fusion: &[
        AppFusionReq {
            link_card: "カリスモン",
            from_name: "グローブモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "グローブモン",
            from_name: "カリスモン",
            cost: 0,
        },
    ],
    properties: &[
        Property::BlastDigivolve,
        Property::SecurityAttack(1),
        Property::Blocker,
        Property::LinkPlus(1),
        Property::Overflow(4),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "{手牌}【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "{手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may link up to 2 [Social], [Navi] or [Tool] trait cards from your hand or this Digimon's digivolution cards to this Digimon without paying the cost. Then, you may delete 1 of your opponent's Digimon with as much or less DP as this Digimon.",
                "【登場時】【進化時】【アタック時】[ターンに1回]自分の手札かこのデジモンの進化元から、特徴に「ソーシャル」/「ナビ」/「ツール」を持つカード2枚までをこのデジモンにコストを支払わずにリンクできる。その後、このデジモンのDP以下の相手のデジモン1体を消滅できる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方手牌中或從此數碼寶貝的進化元中，至多2張擁有「社交」/「導航」/「工具」特徵的卡片不需耗費消耗值即可與此數碼寶貝連線。之後，可以消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以从我方手牌中或此数码宝贝的进化源中，不支付费用将最多2张拥有“社交”/“导航”/“工具”特征的卡牌与此数码宝贝链接。此后，可以消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| main_box(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The App-Fusion pair. Charismon carries a link box (it sits linked on the Globemon) but
    // has NO [Social]/[Navi]/[Tool] trait, so it is never a main-box link candidate.
    static GLOBE: CardDef = CardDef {
        number: "T-GLOBE5",
        name: "グローブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static CHAR: CardDef = CardDef {
        number: "T-CHAR5",
        name: "カリスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 3,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    // Main-box link candidates: a [Social] hand card and a [Tool] digivolution card, both with
    // a [Link Requirement] box; a [Navi] card WITHOUT one (the Q6056 negative).
    static SOC: CardDef = CardDef {
        number: "T-SOC5",
        name: "Socmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        attribute: Attribute::Social,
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
    static TOOL: CardDef = CardDef {
        number: "T-TOOL5",
        name: "Toolmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        attribute: Attribute::Tool,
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
    // A [Social] link card whose [Link Effect] gives the host +1000 DP — the Q4085 timing, one
    // step out: the link lands in the first clause, so the then-part reads 13000.
    static SOC_PLUS: CardDef = CardDef {
        number: "T-SOCP5",
        name: "Socplusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        attribute: Attribute::Social,
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        persistent: &[Persistent {
            active_at: ActiveAt::Link,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
        }],
        ..CardDef::EMPTY
    };
    static NOLINK: CardDef = CardDef {
        number: "T-NOLNK5",
        name: "Navmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        attribute: Attribute::Navi,
        ..CardDef::EMPTY
    };
    static OPP12: CardDef = CardDef {
        number: "T-OPP125",
        name: "T-OPP125",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP13: CardDef = CardDef {
        number: "T-OPP135",
        name: "T-OPP135",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL5",
        name: "T-FILL5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] deletes p0's iid 1 — the ＜Overflow＞ trigger driver.
    static OPP_DEL: CardDef = CardDef {
        number: "T-DEL5",
        name: "T-DEL5",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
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

    // {Hand}[Counter] ＜Blast Digivolve＞ (box #0): while the opponent attacks the player, Gaiamon
    // ACE blast-digivolves out of hand onto a matching source for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        static RED5: CardDef = CardDef {
            number: "T-RED5CT",
            name: "T-RED5CT",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static ATTACKER: CardDef = CardDef {
            number: "T-ATKCT",
            name: "T-ATKCT",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000), // ≤ Gaiamon's 12000 — becomes the main-box "then" delete's candidate
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED5, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RED5CT"]));
        g.players[0].hand = vec!["AD1-005".into()];
        g.players[0].security = vec![SecCard::down("T-RED5CT".into())]; // 1 check → 1 window
        g.players[1].battle.push(inst(20, &["T-ATKCT"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]), // take the blast in the counter window
                Answer::Iids(vec![]),  // decline the resulting delete selection
                Answer::Iids(vec![]),  // decline the second counter window
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("AD1-005"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // Printed statics: App Fusion, keywords, both ordinary circles, and the ACE base name.
    #[test]
    fn printed_statics() {
        assert_eq!(CARD.app_fusion.len(), 2);
        let pairs: Vec<(&str, &str)> = CARD
            .app_fusion
            .iter()
            .map(|r| (r.link_card, r.from_name))
            .collect();
        assert!(pairs.contains(&("カリスモン", "グローブモン")));
        assert!(pairs.contains(&("グローブモン", "カリスモン")));
        assert!(CARD.app_fusion.iter().all(|r| r.cost == 0));
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::SecurityAttack(1)));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::LinkPlus(1)));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "includes the printed rainbow form route"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(5) && r.cost == 4)
        );
        assert_eq!(CARD.also_named, ["ガイアモン"], "§2-3-1-4 ACE suffix");
        assert!(
            social_navi_tool(LiveCard::loose(&SOC))
                && social_navi_tool(LiveCard::loose(&TOOL))
                && social_navi_tool(LiveCard::loose(&NOLINK))
        );
        assert!(
            !social_navi_tool(LiveCard::loose(&CHAR)),
            "plain [Appmon] is not Social/Navi/Tool"
        );
    }

    // §8-4 App Fusion: a Globemon carrying a linked Charismon (target == link_from — the two
    // cards are "linked together") digivolves at cost 0; the link card stacks on top first,
    // then the ACE (§8-4-3), and the §8-4-3-3 draw fires.
    #[test]
    fn app_fusion_cost_0_stacks_link_card_then_ace() {
        let reg = Registry::new(vec![&CARD, &GLOBE, &CHAR, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        let mut glob = inst(1, &["T-GLOBE5"]);
        *glob.links_mut() = vec!["T-CHAR5".into()];
        g.players[0].battle.push(glob);
        g.players[0].hand = vec!["AD1-005".into()];
        g.players[0].deck = vec!["T-FILL5".into(), "T-FILL5".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AppFusion {
            player: 0,
            hand_idx: 0,
            target: 1,
            link_from: 1,
        });
        // The [When Digivolving] main box finds no link candidates and no opponent → no pause.
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-GLOBE5", "T-CHAR5", "AD1-005"],
            "§8-4-3: the link card goes on top, then the app-fusion card"
        );
        assert!(host.links().is_empty(), "the link card was consumed");
        assert_eq!(c.memory, 5, "App Fusion cost 0");
        assert_eq!(c.players[0].hand.len(), 1, "the §8-4-3-3 draw");
    }

    // legal_actions must ENUMERATE the §8-4 "2 such cards linked together" fusion, where the
    // target instance is also the link-card carrier (target == link_from). The enumerator used
    // to skip that pairing, making this card's primary path unreachable from the UI.
    #[test]
    fn legal_actions_offer_the_self_linked_app_fusion() {
        let reg = Registry::new(vec![&CARD, &GLOBE, &CHAR, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        let mut glob = inst(1, &["T-GLOBE5"]);
        *glob.links_mut() = vec!["T-CHAR5".into()];
        g.players[0].battle.push(glob);
        g.players[0].hand = vec!["AD1-005".into()];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.iter().any(|a| matches!(
                a,
                Action::AppFusion {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                    link_from: 1
                }
            )),
            "the self-linked pairing is offered, got {legal:?}"
        );
    }

    // [When Attacking]: link 1 [Social] from hand + 1 [Tool] from own digivolution cards (Q6057
    // mixed sources) for free; the [Navi] card WITHOUT a [Link Requirement] box is never offered
    // (Q6056); then delete the 12000-DP (equal — "as much or less") opponent, not the 13000-DP.
    #[test]
    fn main_box_links_hand_and_stack_then_deletes_leq_dp() {
        let reg = Registry::new(vec![&CARD, &SOC, &TOOL, &NOLINK, &OPP12, &OPP13]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TOOL5", "AD1-005"]));
        g.players[0].hand = vec!["T-SOC5".into(), "T-NOLNK5".into()];
        let mut o = inst(10, &["T-OPP125"]);
        o.suspended = true; // the attackable target
        g.players[1].battle.push(o);
        g.players[1].battle.push(inst(11, &["T-OPP135"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut link_opts: Option<Vec<CardId>> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    link_opts = Some(options);
                    e.answer_choice(Answer::Indices(vec![0, 1])) // both link candidates
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the delete gate
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // Q6056: only the two [Link Requirement]-printing cards were offered.
        assert_eq!(
            link_opts.as_deref(),
            Some(&["T-SOC5".to_string(), "T-TOOL5".to_string()][..]),
            "the [Navi] card without a link box was not a candidate"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["AD1-005"],
            "the [Tool] digivolution card left the stack for the link position"
        );
        assert!(
            host.links().iter().any(|l| l == "T-SOC5")
                && host.links().iter().any(|l| l == "T-TOOL5"),
            "both cards linked for free (Q6057: hand + digivolution-card sources mix)"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-NOLNK5".to_string()],
            "the hand [Social] card was consumed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 12000-DP (equal DP qualifies) opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 13000-DP opponent is above the ≤-DP threshold"
        );
        assert_eq!(c.memory, 5, "both links were free");
    }

    // ＜Overflow (-4)＞: this card moving from the field to the trash costs its owner 4 memory
    // (p0 axis: -3 → -7 during p1's turn).
    // Q4085 (RB1-010) — verbatim: 「その進化元効果が…DPをプラスする効果を発揮するのであれば、
    // DPがプラスされた数値以下の相手のデジモンを消滅できます」. The link lands first, so the
    // then-part reads 12000 + 1000 and reaches the 13000-DP opponent.
    #[test]
    fn a_link_that_adds_dp_raises_the_threshold_the_then_part_reads() {
        let reg = Registry::new(vec![&CARD, &SOC_PLUS, &OPP13]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["AD1-005".into(), "T-SOCP5".into()];
        // The only opponent is above the printed 12000 — reachable only after the link.
        g.players[1].battle.push(inst(11, &["T-OPP135"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the link's +1000 is in force when the then-part reads the threshold"
        );
    }

    #[test]
    fn overflow_field_to_trash_loses_4_memory() {
        let reg = Registry::new(vec![&CARD, &OPP_DEL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3; // p1's turn → memory sits on p1's side (negative on the p0 axis)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["AD1-005"]));
        g.players[1].battle.push(inst(10, &["T-DEL5"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 10 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "AD1-005"),
            "the ACE was deleted to the trash"
        );
        assert_eq!(c.memory, -7, "＜Overflow (-4)＞: the owner lost 4 memory");
    }
}
