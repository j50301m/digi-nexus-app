//! EX11-042 MockingBirdmon（モッキンバーモン） — Digimon / Black / Lv.5 (Ultimate) / DP 7000 / play 7 / Ultimate /
//!   Vaccine / [Machine]/[LIBERATOR].
//! Number: EX11-042 · Name: MockingBirdmon · Card Type: Digimon · Colour: Black · Form: Ultimate ·
//!   Level: 5 · DP: 7000 · Cost: 7 · Attribute: Vaccine · Traits: [Machine]/[LIBERATOR].
//! Digivolve: Black Lv.4: Cost 3.
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Maquinamon] in text: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] You may play 1 [Maquinamon] from your hand or this Digimon's link
//!     cards without paying the cost.
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, delete 1 of your opponent's Digimon with
//!     a play cost of 5 or less.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the
//!     attack target to this Digimon.
//! [Security] (none)
//!
//! References: Q5846, Q5876, Q5877, Q5878, §17.

use crate::card_query::catalog::ex11_042 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_042::DELETE_PICK;
use crate::decision::prompt::catalog::ex11_042::PLAY_GATE;
use crate::decision::prompt::catalog::ex11_042::PLAY_PICK;
use crate::decision::prompt::catalog::ex11_042::REDIRECT_GATE;

/// §2-3-1-2: the card named exactly [Maquinamon] — not "in text" (that is only the SDC gate),
/// and not a substring.
fn is_maquinamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_MAQUINAMON.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: play 1 [Maquinamon] from hand or this Digimon's link cards for
/// free (a single optional "you may" — gate, then the source pick).
fn play_maquinamon_free(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    enum Src {
        Hand(usize),
        Link(usize),
    }
    let mut cands: Vec<(Src, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(is_maquinamon) {
                cands.push((Src::Hand(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&me) {
        for (li, source_id) in inst.link_ids().iter().enumerate() {
            let Some(d) = ctx.registry.get(source_id) else {
                continue;
            };
            if is_maquinamon(d) {
                cands.push((Src::Link(li), source_id.to_string()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_zoned_prompt(
                    opts,
                    cands
                        .iter()
                        .map(|(src, _)| match src {
                            Src::Hand(_) => CardZone::Hand,
                            Src::Link(_) => CardZone::Under,
                        })
                        .collect(),
                    1,
                    1,
                    &PLAY_PICK,
                ),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let op = match cands.get(pos) {
            Some((Src::Hand(i), _)) => Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index: *i,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
            Some((Src::Link(li), _)) => Op::PlayLinkCardAsDigimon {
                host: me,
                link_index: *li,
            },
            None => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Your Turn][Once Per Turn]`: when THIS Digimon gets linked, delete 1 opponent Digimon with play
/// cost ≤5.
fn when_linked_delete(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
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
    let Some(victim) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(5),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing); // no ≤5-cost target → nothing to delete
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
}

/// Inherited `[Opponent's Turn][Once Per Turn]` `When::WhenOpponentAttacks`: you may change the attack
/// target to the CARRIER (this Digimon).
fn inherited_redirect_to_self(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking {
        iid: attacker,
        target,
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing);
    };
    // Self can't redirect an attack it is making; redirecting to the current target is no change.
    if *attacker == me || matches!(target, AttackTarget::Digimon(t) if *t == me) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&REDIRECT_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
        target: AttackTarget::Digimon(me),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-042",
    name: "モッキンバーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Maquinamon] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::Maquinamon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to this Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變更為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为此数码宝贝。",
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
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, delete 1 of your opponent's Digimon with a play cost of 5 or less.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、登場コスト5以下の相手のデジモン1体を消滅させる。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，消滅對方1隻登場消耗值5以下的數碼寶貝。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，消灭对方1只登场费用不高于5的数码宝贝。",
            ),
        },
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
                "[On Play] [When Digivolving] You may play 1 [Maquinamon] from your hand or this Digimon's link cards without paying the cost.",
                "【登場時】【進化時】自分の手札かこのデジモンのリンクカードから、「マキナモン」1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】從我方手牌中或從此數碼寶貝的連線卡片中，1張「瑪奇納獸」不需耗費消耗值即可登場。",
                "【登场时】【进化时】可以从我方手牌中或此数码宝贝的链接卡牌中，不支付费用登场1张“玛机那兽”。",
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
                run: |ctx| play_maquinamon_free(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_maquinamon_free(ctx),
            },
        ),
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_redirect_to_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Maquinamon]-named Digimon (hand / link-card play candidate).
    static MAQUINA: CardDef = CardDef {
        number: "T-MAQ",
        name: "マキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5), // ≤5 → a valid delete target
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6), // >5 → NOT a valid delete target
        ..CardDef::EMPTY
    };
    static LINKER: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        link: Some(LinkReq {
            min_level: Some(3),
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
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
        g.turn_count = 8;
        g.memory = 12;
        g.next_iid = 40;
        g
    }

    // A plain Black Lv.4 body — matches only the printed line (no [Maquinamon] in its text), so the
    // digivolve has exactly one cost line to take.
    static BLACK4: CardDef = CardDef {
        number: "T-B4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [On Play] (effect index 0) end-to-end: paying MockingBirdmon's own play cost free-plays the
    // hand [Maquinamon].
    #[test]
    fn on_play_end_to_end_plays_maquinamon_from_hand() {
        let reg = Registry::new(vec![&CARD, &MAQUINA]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-042".into(), "T-MAQ".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the hand copy
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MAQ")),
            "the [Maquinamon] entered play"
        );
        assert!(c.players[0].hand.is_empty(), "both cards left the hand");
        assert_eq!(
            c.memory,
            12 - 7,
            "only MockingBirdmon's own play cost was paid"
        );
    }

    // [When Digivolving] (effect index 1) end-to-end: the same body off the digivolve registration.
    #[test]
    fn when_digivolving_end_to_end_plays_maquinamon_from_hand() {
        let reg = Registry::new(vec![&CARD, &MAQUINA, &BLACK4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-B4"], &[]));
        g.players[0].hand = vec!["EX11-042".into(), "T-MAQ".into()];
        g.players[0].deck = vec!["T-B4".into(); 3]; // §8-1-3 draw — never a [Maquinamon]
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MAQ")),
            "the [Maquinamon] entered play"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX11-042"),
            "MockingBirdmon sits on its source"
        );
        assert_eq!(c.memory, 12 - 3, "the Black Lv.4 line cost 3");
    }

    // Inherited [Opponent's Turn][OPT] (effect index 3) end-to-end: the opponent's attack on the
    // player is redirected onto the carrier, which then wins the battle.
    #[test]
    fn inherited_redirect_end_to_end() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER]);
        let mut g = base();
        g.turn = 1; // the opponent attacks
        g.memory = -6; // P0-VIEW axis: player 1 acts → negative
        g.players[0]
            .battle
            .push(inst(5, &["EX11-042", "T-HOST"], &[])); // 11000 carrier
        g.players[0].security = vec![SecCard::down("T-ATK".into())];
        g.players[1].battle.push(inst(9, &["T-ATK"], &[])); // 4000 attacker
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true)], // "you may change the attack target to this Digimon"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the redirected attacker lost the battle against the 11000 carrier"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 5),
            "the carrier survived"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "no security was checked — the attack no longer targeted the player"
        );
    }

    // [On Play]: free-play a [Maquinamon] from hand (op-shape via the pure run).
    #[test]
    fn plays_maquinamon_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &MAQUINA]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-042"], &[]));
        g.players[0].hand = vec!["T-MAQ".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-042".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match play_maquinamon_free(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::PlayCardFromZone {
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        ..
                    }
                )),
                "free-plays the hand Maquinamon, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [On Play]: free-play a [Maquinamon] from this Digimon's LINK cards.
    #[test]
    fn plays_maquinamon_from_link_cards_free() {
        let reg = Registry::new(vec![&CARD, &MAQUINA]);
        let mut g = base();
        // MockingBirdmon carries a Maquinamon link card.
        g.players[0].battle.push(inst(1, &["EX11-042"], &["T-MAQ"]));
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-042".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match play_maquinamon_free(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(&(o), crate::OpData::PlayLinkCardAsDigimon {
                        host: expected_instance_0,
                        link_index: 0
                    } if expected_instance_0.eq(&ctx.game.test_reference(1)))),
                "plays the linked Maquinamon as a Digimon, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [Your Turn][OPT]: when MockingBirdmon gets linked, delete 1 opponent Digimon with play cost ≤5
    // (end-to-end via a real Link action).
    #[test]
    fn when_linked_deletes_le5_cost_opponent() {
        let reg = Registry::new(vec![&CARD, &LINKER, &OPP5, &OPP6]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-042"], &[])); // MockingBirdmon (host to be linked)
        g.players[0].hand = vec!["T-LINK".into()];
        g.players[1].battle.push(inst(10, &["T-OPP5"], &[])); // cost 5 → deletable
        g.players[1].battle.push(inst(11, &["T-OPP6"], &[])); // cost 6 → not
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Only the ≤5-cost iid 10 is offered.
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤5-cost offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤5-cost opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the >5-cost opponent survives"
        );
    }

    // Inherited [Opponent's Turn]: an opponent Digimon attacks → redirect to the carrier (buried
    // MockingBirdmon's host).
    #[test]
    fn inherited_redirects_attack_to_self() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER]);
        let answers = [Answer::Bool(true)];
        let mut g = base();
        g.turn = 1; // opponent's (p1's) turn; p0 carries the box
        g.players[0]
            .battle
            .push(inst(5, &["EX11-042", "T-HOST"], &[])); // MockingBirdmon under a host
        g.players[1].battle.push(inst(9, &["T-ATK"], &[]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(5),
            Some("EX11-042".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 9,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenOpponentAttacks,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match inherited_redirect_to_self(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(&(o), crate::OpData::SwitchAttackTarget {
                        target: crate::AttackTargetData::Digimon(expected_instance_0)
                    } if expected_instance_0.eq(&ctx.game.test_reference(5)))),
                "redirects the attack to the carrier (iid 5), got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // No redirect on the CONTROLLER's own turn ([Opponent's Turn] gate).
    #[test]
    fn no_redirect_on_own_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER]);
        let no: [Answer; 0] = [];
        let mut g = base();
        g.turn = 0; // p0's own turn
        g.players[0]
            .battle
            .push(inst(5, &["EX11-042", "T-HOST"], &[]));
        g.players[1].battle.push(inst(9, &["T-ATK"], &[]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(5),
            Some("EX11-042".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 9,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenOpponentAttacks,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                inherited_redirect_to_self(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "[Opponent's Turn] gate → no redirect on the controller's own turn"
        );
    }
}
