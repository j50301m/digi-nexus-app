//! BT23-021 Dosukomon（ドスコモン） — Digimon / Blue·Green / Lv.4 / DP 6000 / play 6 / Sup./Appmon / Game /
//!   [Fighting].
//! Digivolve: 青緑 Lv.3から3; 全 並から3 (rainbow circle; no color restriction).
//! [Special Digivolution Condition]
//!   [App Fusion] [Dokamon] & [Perorimon] & [Musclemon]: Cost 0
//!   (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   [When Digivolving] [When Attacking] [Once Per Turn] You may link 1 level 3 Digimon card from
//!     your hand or this Digimon's digivolution cards to this Digimon without paying the cost.
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, it can't be deleted in battle until
//!     your opponent's turn ends.
//! [Link DP] +3000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect] [When Linking] This Digimon can't be deleted in battle until your opponent's turn
//!   ends.
//!
//! References: Q2396, Q5240, Q5241, Q5242, §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_021::LINK_GATE;
use crate::decision::prompt::catalog::bt23_021::LINK_PICK;

/// A level-3 Digimon card (the free-link candidate; Q5241's ＜Link＞ gate is `link_condition_ok`).
fn lv3_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(3)
}

/// `[When Digivolving]/[When Attacking][OPT]`: link 1 Lv.3 Digimon card (hand / own digivolution
/// cards) onto THIS Digimon for free.
fn link_lv3_free(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;

    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(lv3_digimon) && ctx.link_condition_ok(c, p, &me) {
                cands.push((LinkCandidate::Hand(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&me) {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if ctx.registry.get(c).is_some_and(lv3_digimon) && ctx.link_condition_ok(c, p, &me) {
                cands.push((LinkCandidate::OwnStack(si), c.clone()));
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
            host: me,
            source,
            payment: Payment::WithoutPaying, // 「コストを支払わずに」
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Your Turn][OPT]` `When::AnyLinked` (gate host == self): this Digimon can't be deleted in
/// battle until the opponent's turn ends.
fn self_linked_battle_immunity(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(host) = ctx
        .self_iid
        .clone()
        .clone()
        .filter(|host| members.iter().any(|m| m.host == *host))
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if host != me {
        return Ok(Outcome::Nothing); // "when THIS Digimon gets linked"
    }
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![me],
        immunity: Immunity::DeletionInBattle,
        duration: until_their_turn_end(ctx),
    }]))
}

/// `[Link Effect][When Linking]`: the Digimon this card just linked to can't be deleted in battle
/// until the opponent's turn ends.
fn link_effect_battle_immunity(ctx: &Ctx) -> RunResult {
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(host) = ctx
        .self_iid
        .clone()
        .clone()
        .filter(|host| members.iter().any(|m| m.host == *host))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![host],
        immunity: Immunity::DeletionInBattle,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-021",
    name: "ドスコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 3. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FIGHTING],
    attribute: Attribute::Game,
    form: Form::AppSuper,
    // Q5240: 3 named materials ⇒ all 6 ordered {from, link} pairs.
    app_fusion: &[
        AppFusionReq {
            link_card: "ペロリモン",
            from_name: "ドカモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "マッスルモン",
            from_name: "ドカモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ドカモン",
            from_name: "ペロリモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "マッスルモン",
            from_name: "ペロリモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ドカモン",
            from_name: "マッスルモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ペロリモン",
            from_name: "マッスルモン",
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
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may link 1 level 3 Digimon card from your hand or this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【進化時】【アタック時】[ターンに1回]自分の手札かこのデジモンの進化元から、Lv.3のデジモンカード1枚をこのデジモンにコストを支払わずにリンクできる。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌中或從此數碼寶貝的進化元中，1張Lv.3的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。",
                "【进化时】【攻击时】[每回合1次]可以从我方手牌中或此数码宝贝的进化源中，不支付费用将1张Lv.3的数码宝贝卡牌与此数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, it can't be deleted in battle until your opponent's turn ends.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、相手のターン終了まで、このデジモンはバトルで消滅しない。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，在對方回合結束前，此數碼寶貝在對戰中不會消滅。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，直到对方的回合结束为止，此数码宝贝不会因战斗而被消灭。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[2],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] This Digimon can't be deleted in battle until your opponent's turn ends.",
                "【リンク時】相手のターン終了まで、このデジモンはバトルで消滅しない。",
                "【連線時】在對方回合結束前，此數碼寶貝在對戰中不會消滅。",
                "【链接时】直到对方的回合结束为止，此数码宝贝不会因战斗而被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| link_lv3_free(ctx),
            },
        ),
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| self_linked_battle_immunity(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_effect_battle_immunity(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 Appmon link card whose ＜Link＞ hosts onto anything (empty condition).
    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Link3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static B3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q5240: all 6 ordered App-Fusion pairs; the link box + link DP; §4-24 OR lines.
    #[test]
    fn data_lines() {
        assert_eq!(
            CARD.app_fusion.len(),
            6,
            "3 named materials = 6 ordered pairs (Q5240)"
        );
        let pairs: Vec<(&str, &str)> = CARD
            .app_fusion
            .iter()
            .map(|r| (r.from_name, r.link_card))
            .collect();
        for (from, link) in [
            ("ドカモン", "ペロリモン"),
            ("ドカモン", "マッスルモン"),
            ("ペロリモン", "ドカモン"),
            ("ペロリモン", "マッスルモン"),
            ("マッスルモン", "ドカモン"),
            ("マッスルモン", "ペロリモン"),
        ] {
            assert!(
                pairs.contains(&(from, link)),
                "missing pair {from} + {link} link"
            );
        }
        assert!(CARD.app_fusion.iter().all(|r| r.cost == 0));
        assert_eq!(CARD.link_dp, 3000);
        assert!(
            CARD.link
                .as_ref()
                .is_some_and(|l| l.traits == ["アプモン"] && l.cost == 2)
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
    }

    // [Your Turn][OPT] AnyLinked (host == self): linking onto Dosukomon grants it the in-battle
    // deletion immunity until the opponent's turn ends.
    #[test]
    fn getting_linked_grants_battle_deletion_immunity() {
        let reg = Registry::new(vec![&CARD, &L3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-021"]));
        g.players[0].hand = vec!["T-L3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(
            host.links().iter().any(|l| l == "T-L3"),
            "the link card attached"
        );
        assert!(
            host.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Immune(Immunity::DeletionInBattle)),
            "DeletionInBattle immunity granted on getting linked (Q5242)"
        );
    }

    // [Link Effect][When Linking] (ActiveAt::Link): BT23-021 ITSELF is linked (as a card, from hand)
    // onto an [Appmon] host — the host gets the in-battle deletion immunity.
    #[test]
    fn when_linking_as_link_card_grants_host_battle_immunity() {
        static HOST_APP: CardDef = CardDef {
            number: "T-HAPP",
            name: "Hostappmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::APPMON],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST_APP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(2, &["T-HAPP"])); // the [Appmon] link host
        g.players[0].hand = vec!["BT23-021".into()]; // linked as a card (Q5240's own ＜Link＞)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert!(
            host.links().iter().any(|l| l == "BT23-021"),
            "BT23-021 attached as a link card"
        );
        assert!(
            host.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Immune(Immunity::DeletionInBattle)),
            "the host gained the in-battle deletion immunity via the link effect"
        );
    }

    // [When Digivolving][OPT]: link a Lv.3 Digimon card from hand for free (then AnyLinked also
    // re-grants the immunity — same action).
    #[test]
    fn when_digivolving_links_lv3_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &L3, &B3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B3"])); // a blue Lv.3 digivolve source
        g.players[0].hand = vec!["BT23-021".into(), "T-L3".into()];
        g.players[0].deck = vec!["T-B3".into(); 2]; // the §8-1-3 draw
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
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT23-021"),
            "digivolved"
        );
        assert!(
            host.links().iter().any(|l| l == "T-L3"),
            "the Lv.3 linked for free"
        );
        assert!(
            host.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Immune(Immunity::DeletionInBattle)),
            "AnyLinked fired off the free link too"
        );
    }
}
