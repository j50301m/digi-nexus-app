//! ST22-12 DoGatchmon（ドガッチモン） (ドガッチモン) — Red/Blue Digimon, Lv.4, DP 6000, play cost 6.
//! Digivolve: 赤青 Lv.3から3; 全 並から3 (rainbow circle; no color restriction).
//! Form/Attribute/Type: Sup./Appmon ・ Social ・ Super Search (en oracle; ja 超検索).
//! Effect: [Special Digivolution Condition] [App Fusion] [Gatchmon] & [Navimon] & [Tweetmon]:
//!         Cost 0 (If 2 such cards are linked together, stack the link card on top and
//!         digivolve.)
//!         ＜Raid＞ (When this Digimon attacks, you may switch the target of attack to 1 of
//!         your opponent's unsuspended Digimon with the highest DP.)
//!         [When Attacking] [Once Per Turn] You may link 1 Digimon card with the [Social],
//!         [Navi] or [Tool] trait from your hand or this Digimon's digivolution cards to this
//!         Digimon with the link cost reduced by 2.
//!         [Link DP] +3000 DP
//!         [Link Condition] ＜Link＞ [Appmon] trait: Cost 2 (Plug this card from the hand or
//!         battle area sideways into the specified Digimon in the battle area.)
//!         [Link Effect] [When Linking] Return 1 of your opponent's 5000 DP or lower Digimon
//!         to the bottom of the deck.
//! Inherited: (none)
//! ja: [特殊進化] 〔アプ合体〕「ガッチモン」＆「ナビモン」＆「ツブモン」:コスト0
//!     ≪突進≫【アタック時】[ターンに1回]自分の手札かこのデジモンの進化元から、特徴に
//!     「ソーシャル」/「ナビ」/「ツール」を持つデジモンカード1枚をこのデジモンに支払うリンク
//!     コスト-2でリンクできる。[リンクDP] DP+3000 [リンク条件] 〈リンク〉特徴「アプモン」:コスト2
//!     [リンク中効果]【リンク時】DP5000以下の相手のデジモン1体をデッキの下に戻す。
//!
//! References: §1-3-9, §16-23, §2-5, §2-6, §8-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_12::BOUNCE_PROMPT;
use crate::decision::prompt::catalog::st22_12::LINK_GATE;
use crate::decision::prompt::catalog::st22_12::LINK_PICK;

/// "with the [Social], [Navi] or [Tool] trait" (rule-trait view).
fn social_navi_or_tool(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::st22_12::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::st22_12::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::st22_12::TRAIT_EXACT_3.matches(&d)
}

/// `[When Attacking] [Once Per Turn]`: optionally link 1 qualifying Digimon card from the
/// hand or this Digimon's own digivolution cards, with the link cost reduced by 2.
fn when_attacking_link(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };

    // A candidate must be a Digimon card with one of the three traits AND carry a `[Link]`
    // box whose condition accepts THIS host (the −2 discounts only the cost, §10-1).
    let accept = |c: &CardId| {
        ctx.registry
            .get(c)
            .is_some_and(|d| d.printed_card_type() == CardType::Digimon && social_navi_or_tool(d))
            && ctx.link_condition_ok(c, ctx.controller, &host)
    };
    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if accept(c) {
                cands.push((LinkCandidate::Hand(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&host) {
        // Only cards BELOW the top are digivolution cards (the host's face never unstacks) —
        // which is the whole index domain `under_cards` offers.
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let card = source_id.to_string();
            if accept(&card) {
                cands.push((LinkCandidate::OwnStack(si), card));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_GATE, |ctx| {
        let requests: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
        let Some((_, source)) = ctx
            .choose_link_sources_prompt(ctx.self_iid.clone(), &requests, (1, 1), &LINK_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
            host,
            source,
            payment: Payment::PrintedCost { discount: 2 },
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Link Effect] [When Linking]`: return 1 opponent Digimon with ≤5000 DP to the deck
/// bottom (mandatory pick; no candidate ⇒ skipped).
fn when_linking_bounce(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(5000),
            false,
            &BOUNCE_PROMPT,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToDeckBottom { iid, top: false }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST22-12",
    name: "ドガッチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // Printed rainbow circle: any-color 並, cost 3. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SUPER_SEARCH],
    attribute: Attribute::Social,
    form: Form::AppSuper,
    // §8-4: "[Gatchmon] & [Navimon] & [Tweetmon]: Cost 0" — every ordered link-card/source
    // pair of the three materials. The Gatchmon↔Navimon pairs are LIVE (BT21-009 /
    // BT21-047); only the [Tweetmon] pairs are still unreachable (P-190 promo).
    app_fusion: &[
        AppFusionReq {
            link_card: "ガッチモン",
            from_name: "ナビモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ガッチモン",
            from_name: "ツブモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ナビモン",
            from_name: "ガッチモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ナビモン",
            from_name: "ツブモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ツブモン",
            from_name: "ガッチモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ツブモン",
            from_name: "ナビモン",
            cost: 0,
        },
    ],
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
    properties: &[Property::Raid],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may link 1 Digimon card with the [Social], [Navi] or [Tool] trait from your hand or this Digimon's digivolution cards to this Digimon with the link cost reduced by 2.",
                "【アタック時】[ターンに1回]自分の手札かこのデジモンの進化元から、特徴に「ソーシャル」/「ナビ」/「ツール」を持つデジモンカード1枚をこのデジモンに支払うリンクコスト-2でリンクできる。",
                "【攻擊時】［每回合1次］從我方手牌中或從此數碼寶貝的進化元中，1張擁有「社交」/「導航」/「工具」特徵的數碼寶貝卡耗費連線消耗值-2即可與此數碼寶貝連線 。",
                "【攻击时】[每回合1次]可以从我方手牌中或此数码宝贝的进化源中，将1张拥有“社交”/“导航”/“工具”特征的数码宝贝卡牌以需支付的链接费用-2与此数码宝贝链接。",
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
                "[When Linking] Return 1 of your opponent's 5000 DP or lower Digimon to the bottom of the deck.",
                "【リンク時】DP5000以下の相手のデジモン1体をデッキの下に戻す。",
                "【連線時】將對方1隻DP值5000以下的數碼寶貝放回卡組下面。",
                "【链接时】将对方1只DP不高于5000的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_link(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_bounce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A linkable [Social] Digimon: LinkReq cost 2, no condition (accepts any host).
    static LDIGI: CardDef = CardDef {
        number: "T-LDIGI",
        name: "Socialmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        traits: &[],
        attribute: Attribute::Social,
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 1000,
        ..CardDef::EMPTY
    };
    // A [Social] Digimon WITHOUT a [Link] box — never a link candidate.
    static NOLINK: CardDef = CardDef {
        number: "T-NOLINK",
        name: "Nolinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        traits: &[],
        attribute: Attribute::Social,
        ..CardDef::EMPTY
    };
    static OPP4000: CardDef = CardDef {
        number: "T-OPP4",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    static OPP6000: CardDef = CardDef {
        number: "T-OPP6",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };
    static SEC3000: CardDef = CardDef {
        number: "T-SEC3",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &LDIGI, &NOLINK, &OPP4000, &OPP6000, &SEC3000])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // (row 10): the App Fusion lines are LIVE with the real BT21 materials — a
    // Navimon (BT21-047) linked into a Gatchmon (BT21-009) app-fuses into ST22-12 for cost 0.
    // Mutation-proof: drop the `{link_card:"ナビモン", from_name:"ガッチモン"}` line → this fails.
    #[test]
    fn app_fusion_with_real_bt21_materials() {
        let gatchmon = crate::cards::card("BT21-009").expect("BT21-009 registered");
        let navimon = crate::cards::card("BT21-047").expect("BT21-047 registered");
        let reg = Registry::new(vec![&CARD, gatchmon, navimon, &SEC3000]);
        let mut g = game();
        // The real Gatchmon with the real Navimon plugged in ("2 such cards linked together").
        let mut host = inst(1, &["BT21-009"]);
        *host.links_mut() = vec!["BT21-047".into()];
        g.players[0].battle.push(host);
        g.players[0].hand = vec!["ST22-12".into()];
        g.players[0].deck = vec!["T-SEC3".into(), "T-SEC3".into()]; // §8-4-3-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AppFusion {
            player: 0,
            hand_idx: 0,
            target: 1,
            link_from: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline any optional BT21 boxes
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["BT21-009", "BT21-047", "ST22-12"],
            "§8-4-3: the Navimon link card stacked on top, then DoGatchmon"
        );
        assert!(host.links().is_empty(), "the link card was consumed");
        assert_eq!(c.memory, 5, "App Fusion cost 0");
    }

    // [When Attacking]: a qualifying hand card links with the cost reduced by 2 (2 − 2 = 0,
    // no memory move); a trait-matching card WITHOUT a [Link] box is not offered.
    #[test]
    fn when_attacking_links_from_hand_with_discount() {
        let reg = reg();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["ST22-12"]));
        g.players[0].hand = vec!["T-NOLINK".into(), "T-LDIGI".into()];
        g.players[1].security = vec!["T-SEC3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );

        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChoosePendingEffect { .. }
        ));
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        // Only the [Link]-carrying Socialmon is offered (T-NOLINK has no [Link] box).
        match e.decision().expect("card pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(options, &vec!["T-LDIGI".to_string()]);
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].links(), vec!["T-LDIGI".to_string()]);
        assert_eq!(c.players[0].hand, vec!["T-NOLINK".to_string()]);
        assert_eq!(c.memory, 5, "link cost 2 − 2 = 0 — no memory moved");
        assert_eq!(
            c.players[1].security.len(),
            0,
            "the attack then checked security (6000+1000 beats the 3000 Security Digimon)"
        );
        assert_eq!(c.players[0].battle.len(), 1, "the checker survived");
    }

    // [When Attacking]: an own digivolution card (below the top) is a legal source — it
    // leaves the stack and becomes a link card.
    #[test]
    fn when_attacking_links_from_own_digivolution_cards() {
        let reg = reg();
        let mut g = game();
        // Socialmon sits UNDER the DoGatchmon top as a digivolution card.
        g.players[0].battle.push(inst(1, &["T-LDIGI", "ST22-12"]));
        g.players[1].security = vec!["T-SEC3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChoosePendingEffect { .. }
        ));
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        // the gate
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // the only candidate
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["ST22-12".to_string()],
            "the under-card left the stack"
        );
        assert_eq!(c.players[0].battle[0].links(), vec!["T-LDIGI".to_string()]);
        assert_eq!(c.memory, 5, "cost 2 − 2 = 0");
    }

    // [When Linking]: linking THIS card (the action pays its full cost 2) onto an [Appmon]
    // host bounces 1 opponent Digimon with ≤5000 DP to the deck bottom — and a host that
    // already carries this card does NOT re-fire it when a DIFFERENT link card arrives.
    #[test]
    fn when_linking_bounces_low_dp_only_for_just_linked_card() {
        static CAPACITY: CardDef = CardDef {
            number: "T-CAPACITY",
            persistent: &[Persistent {
                active_at: ActiveAt::Inherited,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Keyword(Property::LinkPlus(1))]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD, &LDIGI, &NOLINK, &OPP4000, &OPP6000, &SEC3000, &CAPACITY,
        ]);
        let mut g = game();
        g.players[0].hand = vec!["ST22-12".into()];
        g.players[0]
            .battle
            .push(inst(1, &["T-CAPACITY", "ST22-12"])); // an [Appmon]-trait host
        g.players[1].battle.push(inst(10, &["T-OPP4"])); // 4000 ≤ 5000 — bounceable
        g.players[1].battle.push(inst(11, &["T-OPP6"])); // 6000 — excluded
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("bounce pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(options, &vec![10], "only the ≤5000 DP Digimon is offered");
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        {
            let c = e.committed();
            assert_eq!(c.players[0].battle[0].links(), vec!["ST22-12".to_string()]);
            assert_eq!(c.memory, 3, "the action link paid its full cost 2");
            assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
            assert_eq!(
                c.players[1].deck.first().map(|card| card.as_str()),
                Some("T-OPP4"),
                "the bounced Digimon went to the deck BOTTOM"
            );
        }
        // A DIFFERENT link card arriving on the same host must not re-fire the resident
        // ST22-12 link card's [When Linking] (Sim::complete_link enqueues only the
        // just-linked card) — no decision appears, the remaining opponent stays.
        let mut g2 = e.committed().clone();
        g2.players[0].hand = vec!["T-LDIGI".into()];
        g2.memory = 5;
        let mut e2 = Engine::new(g2, &reg);
        let r = e2.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e2.committed().players[0].battle[0].links().len(), 2);
        assert!(e2.committed().players[1].battle.iter().any(|i| i.iid == 11));
    }
}
