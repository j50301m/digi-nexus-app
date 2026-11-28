//! BT23-033 Beautymon（ビューティモン） — Digimon / Yellow·Black / Lv.5 / DP 8000 / play 8 / Ult./Appmon / Life /
//!   [Beauty].
//! Digivolve: 黄黒 Lv.4から4; 全 超から4 (rainbow circle; no color restriction).
//! [Effect]
//!   [Special Digivolution Condition] [App Fusion] [Coordemon] & [Consulmon]: Cost 0
//!     (If 2 such cards are linked together, stack the link card on top and digivolve.)
//!   ＜Barrier＞
//!   [On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your trash or
//!     this Digimon's digivolution cards to this Digimon without paying the cost.
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 5 or fewer security
//!     cards, ＜Recovery +1 ≪Deck≫＞. Then, to 1 of your opponent's Digimon, give -1000 DP until
//!     their turn ends for each of your security cards.
//! [Link DP] +4000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3
//! [Link Effect] [When Linking] Until your opponent's turn ends, their effects can't return this
//!   Digimon to hands or decks or affect it with ＜De-Digivolve＞ effects.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q5280, Q5281.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_033::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt23_033::LINK_SELF_GATE;
use crate::decision::prompt::catalog::bt23_033::LINK_SELF_PICK;

/// `[On Play]/[When Digivolving]`: link a Lv.≤4 ＜Link＞-carrying Digimon card (trash or own
/// digivolution cards) onto SELF for free (Q5280 via `link_condition_ok`).
fn link_le4_to_self(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };

    let accept = |c: &CardId| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
        }) && ctx.link_condition_ok(c, ctx.controller, &host) // Q5280: must carry ＜Link＞
    };
    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.trash(ctx.controller).iter().enumerate() {
            if accept(c) {
                cands.push((LinkCandidate::Trash(i), c.clone()));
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

/// `[Your Turn][OPT]` `When::AnyLinked` (host == self): ≤5 security → ＜Recovery +1＞; then
/// (unconditionally, Q5281) -1000 × your security count to 1 opponent Digimon.
fn when_linked(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    if ctx.game.security_len(p) <= 5 {
        Ok(Outcome::then_sequence(
            vec![Op::ToSecurityFromDeck { player: p, n: 1 }],
            |ctx, _| debuff_per_security(ctx),
        ))
    } else {
        debuff_per_security(ctx)
    }
}

fn debuff_per_security(ctx: &Ctx) -> RunResult {
    let count = ctx.game.security_len(ctx.controller) as i32;
    // Q5281: the DP half is independent of the recovery condition.
    if count > 0
        && let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -1000 * count,
            duration: until_their_turn_end(ctx),
        }]));
    }
    Ok(Outcome::Nothing)
}

/// `[Link Effect] [When Linking]`: the HOST can't be returned to hand/deck or ＜De-Digivolve＞d by
/// the opponent's effects until their turn ends (N7 opponent-scoped immunities).
fn link_when_linking(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantImmunity {
            targets: vec![host.clone()],
            immunity: Immunity::ReturnByOpponentEffects,
            duration: dur.clone(),
        },
        Op::GrantImmunity {
            targets: vec![host],
            immunity: Immunity::DeDigivolveByOpponentEffects,
            duration: dur,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-033",
    name: "ビューティモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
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
            colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::BEAUTY],
    attribute: Attribute::Life,
    form: Form::AppUltimate,
    app_fusion: &[
        AppFusionReq {
            link_card: "コンサルモン",
            from_name: "コーデモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "コーデモン",
            from_name: "コンサルモン",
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
    properties: &[Property::Barrier],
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
                "[On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your trash or this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【登場時】【進化時】自分のトラッシュかこのデジモンの進化元から、Lv.4以下のデジモンカード1枚をこのデジモンにコストを支払わずにリンクできる。",
                "【登場時】【進化時】從我方廢卡區中或從此數碼寶貝的進化元中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。",
                "【登场时】【进化时】可以从我方废弃区中或此数码宝贝的进化源中，不支付费用将1张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 5 or fewer security cards, ＜Recovery +1 ≪Deck≫＞. Then, to 1 of your opponent's Digimon, give -1000 DP until their turn ends for each of your security cards.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、自分のセキュリティが5枚以下なら、≪リカバリー+1《デッキ》≫。その後、相手のターン終了まで、相手のデジモン1体を自分のセキュリティ1枚ごとに、DP-1000。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，若我方安全區卡片在5張以下，《復活+1《卡組》》。之後，在對方回合結束前，我方安全區每有1張卡片，對方1隻數碼寶貝的DP值-1000。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，若我方持有的安防卡牌不多于5张，则《恢复+1〈卡组〉》。此后，直到对方的回合结束为止，我方每持有1张安防卡牌，对方1只数码宝贝的DP-1000。",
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
                "[When Linking] Until your opponent's turn ends, their effects can't return this Digimon to hands or decks or affect it with ＜De-Digivolve＞ effects.",
                "【リンク時】相手のターン終了まで、このデジモンは相手の効果で手札/デッキに戻らず、≪退化≫の効果を受けない。",
                "【連線時】在對方回合結束前，此數碼寶貝不會因對方的效果而放回手牌/卡組、也不受《退化》的效果影響。",
                "【链接时】直到对方的回合结束为止，此数码宝贝不会因对方的效果而放回到手牌/卡组，且不受到《退化》效果影响。",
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
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_when_linking(ctx),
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
    // A Lv.4 with NO ＜Link＞ box — Q5280: never a link candidate.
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
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.app_fusion.len(), 2, "both App Fusion pair orders");
        assert!(CARD.properties.contains(&Property::Barrier));
        assert_eq!(CARD.link_dp, 4000);
        assert_eq!(CARD.link.as_ref().map(|l| l.cost), Some(3));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "アプモン"));
    }

    // [On Play]: link a ＜Link＞-carrying Lv.4 from the TRASH onto self for free; the no-＜Link＞
    // trash card is not a candidate (Q5280). The self-link then fires the AnyLinked box (6
    // security > 5 → no recovery; no opponent Digimon → no debuff pick).
    #[test]
    fn on_play_links_from_trash() {
        let reg = Registry::new(vec![&CARD, &APP4, &NOLINK4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-033".into()];
        g.players[0].trash = vec!["T-NL4".into(), "T-APP4".into()];
        g.players[0].security = vec!["T-FILL".into(); 6];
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
                        "Q5280: the ＜Link＞-less card is not offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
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
            .find(|i| i.stack_top().is_some_and(|t| t == "BT23-033"))
            .expect("Beautymon on the field");
        assert_eq!(me.links().len(), 1, "linked the trash card onto itself");
        assert!(
            !c.players[0].trash.iter().any(|t| t == "T-APP4"),
            "the linked card left the trash"
        );
        assert_eq!(c.players[0].security.len(), 6, "6 > 5 → no recovery");
    }

    // [When Digivolving]: the identical self-link body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_links_from_trash() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &APP4, &NOLINK4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT23-033".into()];
        g.players[0].deck = vec!["T-SRC4".into(); 2]; // §8-1-3 digivolve draw
        g.players[0].trash = vec!["T-NL4".into(), "T-APP4".into()];
        g.players[0].security = vec!["T-FILL".into(); 6];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT23-033"),
            "digivolved"
        );
        assert_eq!(me.links().len(), 1, "linked the trash card onto itself");
    }

    // AnyLinked (link a hand card onto Beautymon): ≤5 security → recovery, then the debuff counts
    // the RECOVERED card too (2 + 1 = 3 → -3000).
    #[test]
    fn any_linked_recovers_then_debuffs_per_security() {
        let reg = Registry::new(vec![&CARD, &APP4, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-033"]));
        g.players[0].hand = vec!["T-APP4".into()];
        g.players[0].security = vec!["T-FILL".into(); 2];
        g.players[0].deck = vec!["T-FILL".into(); 3];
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
            if e.decision().unwrap().prompt.label.as_ref() == Some(&DEBUFF_PICK) {
                assert_eq!(e.game().players[0].security.len(), 3);
                assert_eq!(e.game().players[0].deck.len(), 2);
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 3, "＜Recovery +1＞ (2 → 3)");
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            15000 - 3000,
            "-1000 × 3 security (the recovered card counts)"
        );
    }

    // [Link Effect] [When Linking]: linking Beautymon onto an [Appmon] host grants the HOST both
    // N7 opponent-scoped immunities.
    #[test]
    fn when_linking_grants_host_the_two_immunities() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT23-033".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.memory, 2, "link cost 3 paid (5 → 2)");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.links().len(), 1);
        assert!(
            host.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::ReturnByOpponentEffects))),
            "return immunity granted to the host"
        );
        assert!(
            host.buffs().iter().any(|b| matches!(
                b.kind,
                BuffKind::Immune(Immunity::DeDigivolveByOpponentEffects)
            )),
            "＜De-Digivolve＞ immunity granted to the host"
        );
    }
}
