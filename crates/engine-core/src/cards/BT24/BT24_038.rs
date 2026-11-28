//! BT24-038 Biomon（バイオモン） — Digimon / Yellow·Green / Lv.5 / DP 8000 / play 8 / Ult./Appmon / Life /
//!   [Life].
//! Digivolve: 黄緑 Lv.4から4; 全 超から4 (rainbow circle; no color restriction).
//! [Special Digivolution Condition] [App Fusion] [Docmon] & [Medicmon]: Cost 0
//!   (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   ＜Fortitude＞
//!   [On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your hand or
//!     this Digimon's digivolution cards to this Digimon without paying the cost.
//!   [All Turns] [Once Per Turn] When this Digimon gets linked, 1 of your opponent's Digimon gets
//!     -7000 DP for the turn.
//! [Link DP] DP+4000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3
//! [Link Effect] [When Linking] 1 of your opponent's Digimon gets -7000 DP for the turn.
//! [Inherited] (none)
//!
//! References: Q5620.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_038::LINK_SELF_GATE;
use crate::decision::prompt::catalog::bt24_038::LINK_SELF_PICK;
use crate::decision::prompt::catalog::bt24_038::LINKED_DEBUFF_PICK;

/// `[On Play]/[When Digivolving]`: link a Lv.≤4 ＜Link＞-carrying Digimon card (hand or own
/// digivolution cards) onto SELF for free (Q5620 via `link_condition_ok`).
fn link_le4_to_self(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };

    let accept = |c: &CardId| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
        }) && ctx.link_condition_ok(c, ctx.controller, &host) // Q5620: must carry ＜Link＞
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
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if accept(c) {
                cands.push((LinkCandidate::OwnStack(si), c.clone()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_SELF_GATE, |ctx| {
        let requests: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
        let Some((_, source)) = ctx
            .choose_link_sources_prompt(ctx.self_iid.clone(), &requests, (1, 1), &LINK_SELF_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
            host,
            source,
            payment: Payment::WithoutPaying, // 「コストを支払わずに」
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns][OPT]` `When::AnyLinked` (host == self): -7000 to 1 opponent Digimon (mandatory).
fn when_this_gets_linked(ctx: &Ctx) -> RunResult {
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    debuff_7000(ctx)
}

/// `[Link Effect] [When Linking]` (host acting) + the AnyLinked payload: -7000 to 1 opponent
/// Digimon for the turn (mandatory pick).
fn debuff_7000(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LINKED_DEBUFF_PICK)? {
        Some(t) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: t,
            delta: -7000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT24-038",
    name: "バイオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 超, cost 4. Form is a trait.
        DigivolveReq {
            traits: &["超"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::LIFE],
    attribute: Attribute::Life,
    form: Form::AppUltimate,
    app_fusion: &[
        AppFusionReq {
            link_card: "メディックモン",
            from_name: "ドクモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ドクモン",
            from_name: "メディックモン",
            cost: 0,
        },
    ],
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 4000,
    properties: &[Property::Fortitude],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your hand or this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【登場時】【進化時】自分の手札かこのデジモンの進化元から、Lv.4以下のデジモンカード1枚をこのデジモンにコストを支払わずにリンクできる。",
                "【登場時】【進化時】從我方手牌中或從此數碼寶貝的進化元中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。",
                "【登场时】【进化时】可以从我方手牌中或此数码宝贝的进化源中，不支付费用将1张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon gets linked, 1 of your opponent's Digimon gets -7000 DP for the turn.",
                "【お互いのターン】[ターンに1回]このデジモンがリンクしたとき、ターン終了まで、相手のデジモン1体をDP-7000。",
                "【雙方回合】［每回合1次］此數碼寶貝連線時，在回合結束前，對方1隻數碼寶貝的DP值-7000。",
                "【双方的回合】[每回合1次]当此数码宝贝进行链接时，直到回合结束为止，对方1只数码宝贝的DP-7000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[3],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] 1 of your opponent's Digimon gets -7000 DP for the turn.",
                "【リンク時】ターン終了まで、相手のデジモン1体をDP-7000。",
                "【連線時】在回合結束前，對方1隻數碼寶貝的DP值-7000。",
                "【链接时】直到回合结束为止，对方1只数码宝贝的DP-7000。",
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
                run: |ctx| link_le4_to_self(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_le4_to_self(ctx),
            },
        ),
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_this_gets_linked(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_7000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APP4: CardDef = CardDef {
        number: "T-APP4",
        name: "App4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 3,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 2000,
        ..CardDef::EMPTY
    };
    // A Lv.4 with NO ＜Link＞ box — Q5620: never a link candidate.
    static NOLINK4: CardDef = CardDef {
        number: "T-NL4",
        name: "NoLink4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // Yellow Lv.4 digivolve target for the printed line (cost 4).
    static HOST4Y: CardDef = CardDef {
        number: "T-H4Y",
        name: "Host4ymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.app_fusion.len(), 2, "both App Fusion pair orders");
        assert!(CARD.app_fusion.iter().all(|r| r.cost == 0));
        assert!(CARD.properties.contains(&Property::Fortitude));
        assert_eq!(CARD.link_dp, 4000);
        assert_eq!(CARD.link.as_ref().map(|l| l.cost), Some(3));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "colored level routes use OR; the form route accepts any color"
        );
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "includes the printed rainbow form route"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "アプモン"));
    }

    // [On Play]: link a ＜Link＞-carrying Lv.4 from the HAND onto self for free; the ＜Link＞-less
    // hand card is not a candidate (Q5620). The self-link then fires the AnyLinked -7000.
    #[test]
    fn on_play_links_from_hand_free_and_any_linked_debuffs() {
        let reg = Registry::new(vec![&CARD, &APP4, &NOLINK4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-038".into(), "T-NL4".into(), "T-APP4".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-APP4".to_string()],
                        "Q5620: the ＜Link＞-less card is not offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.memory,
            9 - 8,
            "play cost 8 paid; the link itself was free"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "BT24-038"))
            .expect("Biomon on the field");
        assert_eq!(me.links().len(), 1, "linked the hand card onto itself");
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            15000 - 7000,
            "the [All Turns] gets-linked box debuffed -7000"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, me.iid),
            8000 + 2000,
            "the linked card's [Link DP] rides the host"
        );
    }

    // AnyLinked also fires on the OPPONENT's turn ([All Turns]) via a hand link action — and only
    // for a link onto BIOMON (host == self).
    #[test]
    fn any_linked_fires_on_a_normal_link_action() {
        let reg = Registry::new(vec![&CARD, &APP4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-038"]));
        g.players[0].hand = vec!["T-APP4".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.memory,
            5 - 3,
            "the ＜Link＞ cost 3 was paid (a normal link)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            15000 - 7000,
            "gets-linked → -7000"
        );
    }

    // [Link Effect] [When Linking]: linking BIOMON onto an [Appmon] host fires the -7000.
    #[test]
    fn when_linking_as_link_card_debuffs() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT24-038".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 5 - 3, "link cost 3 paid");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.links().len(), 1);
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            15000 - 7000,
            "[When Linking] → -7000"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            8000 + 4000,
            "Biomon's [Link DP] +4000 rides the host"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Biomon free-links a ＜Link＞-carrying hand card onto itself.
    #[test]
    fn when_digivolving_links_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &HOST4Y, &APP4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-H4Y"]));
        g.players[0].hand = vec!["BT24-038".into(), "T-APP4".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Biomon on the field");
        assert_eq!(me.links().len(), 1, "linked the hand card onto itself");
    }
}
