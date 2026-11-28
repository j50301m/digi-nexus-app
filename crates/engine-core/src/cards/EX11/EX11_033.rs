//! EX11-033 Maneuvermon（マニューバモン） — Digimon / Green / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus /
//!   [Beast]/[LIBERATOR].
//! Digivolve: Green Lv.4: Cost 3.
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Maquinamon] in text: Cost 3.
//! [Effect]
//!   [When Moving] [When Digivolving] You may play 1 [Maquinamon] from your hand or this Digimon's
//!     link cards without paying the cost.
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, suspend 1 of your opponent's Digimon.
//!     Then, 1 of their Digimon can't unsuspend until their turn ends.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, this
//!     Digimon may unsuspend.
//! [Security] (none)
//!
//! References: Q5846, Q5847, Q5849, Q5850, §2-3-1-2.

use crate::card_query::catalog::ex11_033 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_033::PLAY_GATE;
use crate::decision::prompt::catalog::ex11_033::PLAY_PICK;
use crate::decision::prompt::catalog::ex11_033::SKIP_PICK;
use crate::decision::prompt::catalog::ex11_033::SUSPEND_PICK;
use crate::decision::prompt::catalog::ex11_033::UNSUSPEND_SELF;

/// §2-3-1-2: the card named exactly [Maquinamon] — not "in text" (Q5846), and not a substring.
fn is_maquinamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_MAQUINAMON.matches(&d)
}

/// `[When Moving]`/`[When Digivolving]`: play 1 [Maquinamon] from hand or this Digimon's link cards
/// for free (a single optional "you may" — gate, then the source pick).
fn play_maquinamon_free(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // Candidates as (source, card): Hand(index) or Link(link_index).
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

/// `[Your Turn][Once Per Turn]` `When::AnyLinked` (gate host == self, your turn): suspend 1 opponent
/// Digimon, then 1 of their Digimon can't unsuspend (Q5847 — a SEPARATE pick).
fn when_linked_suspend_lock(ctx: &Ctx) -> RunResult {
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
    if host != me || ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "this Digimon gets linked", [Your Turn]
    }
    let suspend = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
        .map(|iid| Op::Suspend { iid });
    let lock = |ctx: &Ctx| -> RunResult {
        Ok(
            match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SKIP_PICK)? {
                Some(iid) => Outcome::Sequence(vec![Op::Restrict {
                    iid,
                    restriction: Restriction::Unsuspend,
                    duration: until_their_turn_end(ctx),
                }]),
                None => Outcome::Nothing,
            },
        )
    };
    match suspend {
        Some(op) => Ok(Outcome::then_sequence(vec![op], move |ctx, _| lock(ctx))),
        None => lock(ctx),
    }
}

/// Inherited `[All Turns][Once Per Turn]` `When::WhenWinningBattle` (self): after THIS Digimon wins a
/// battle it MAY unsuspend.
fn when_winning_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_SELF)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-033",
    name: "マニューバモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, this Digimon may unsuspend.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，可以将此数码宝贝转换为活跃状态。",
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
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, suspend 1 of your opponent's Digimon. Then, 1 of their Digimon can't unsuspend until their turn ends.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、相手のデジモン1体をレストさせる。その後、相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，使對方1隻數碼寶貝休息。之後，在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，将对方的1只数码宝贝转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [When Digivolving]",
                "【移動時】【進化時】",
                "【移動時】【進化時】",
                "【移动时】【进化时】",
            )),
            text: PromptText::new(
                "[When Moving] [When Digivolving] You may play 1 [Maquinamon] from your hand or this Digimon's link cards without paying the cost.",
                "【移動時】【進化時】自分の手札かこのデジモンのリンクカードから、「マキナモン」1枚をコストを支払わずに登場できる。",
                "【移動時】【進化時】從我方手牌中或從此數碼寶貝的連線卡片中，1張「瑪奇納獸」不需耗費消耗值即可登場。",
                "【移动时】【进化时】可以从我方手牌中或此数码宝贝的链接卡牌中，不支付费用登场1张“玛机那兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenMoving,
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
                run: |ctx| when_linked_suspend_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_winning_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Maquinamon]-named Digimon (a valid free-play target; also a link card / hand card).
    static MAQ: CardDef = CardDef {
        number: "EX11-027",
        name: "マキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // A plain Green Lv.4 that can be linked onto Maneuvermon (drives the "gets linked" box).
    static LK4: CardDef = CardDef {
        number: "T-LK4",
        name: "Lk4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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
    // An opponent Digimon (the suspend / lock target).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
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
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert_eq!(
            CARD.digivolve[1].in_text,
            Some(TextToken::Maquinamon),
            "SDC reads [Maquinamon] in text"
        );
        assert!(
            is_maquinamon(LiveCard::loose(&MAQ)),
            "bare [Maquinamon] name reference"
        );
    }

    // A weak opponent body — a battle the carrier is certain to win.
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // effect[0] [When Moving]: the §6-4 breeding→battle move fires the same free [Maquinamon] play.
    #[test]
    fn when_moving_plays_maquinamon_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &MAQ, &LK4]);
        let mut g = base();
        g.phase = Phase::Breeding;
        g.players[0].deck = vec!["T-LK4".into(); 3];
        g.players[0].hand = vec!["EX11-027".into()];
        g.players[0].breeding.push(inst(7, &["EX11-033"], &[]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            &[
                Answer::Number(1),                                          // breeding: "move"
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the hand [Maquinamon]
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 7),
            "Maneuvermon moved into the battle area"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-027")),
            "the [Maquinamon] entered play for free"
        );
        assert_eq!(c.memory, 8, "both the move and the play cost nothing");
    }

    // effect[3] inherited [All Turns][OPT]: deleting an opponent's Digimon in battle lets the
    // carrier unsuspend — it was suspended by its own attack declaration.
    #[test]
    fn inherited_battle_win_unsuspends_the_carrier() {
        let reg = Registry::new(vec![&CARD, &LK4, &WEAK]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["EX11-033", "T-LK4"], &[])); // 4000, wears the box
        let mut target = inst(10, &["T-WEAK"], &[]);
        target.suspended = true; // §11-2-7: only a suspended Digimon may be attacked
        g.players[1].battle.push(target);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 2000 DP Digimon was deleted in battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the carrier unsuspended after the battle win"
        );
    }

    // effect[1] [When Digivolving]: free-play a [Maquinamon] from the hand.
    #[test]
    fn plays_maquinamon_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &MAQ, &LK4]);
        let mut g = base();
        // Maneuvermon in play digivolving from a Lv.4 base; a [Maquinamon] in hand to free-play.
        g.players[0].battle.push(inst(1, &["T-LK4"], &[]));
        g.players[0].hand = vec!["EX11-033".into(), "EX11-027".into()];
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-027")),
            "the [Maquinamon] entered play for free"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "EX11-027"),
            "it left the hand"
        );
    }

    // effect[1] [Your Turn] AnyLinked: when a card is linked onto Maneuvermon, suspend 1 opponent
    // Digimon + lock 1. Driven via a [Main] link op.
    #[test]
    fn gets_linked_suspends_and_locks() {
        static LINKER: CardDef = CardDef {
            number: "T-LINKER",
            name: "Linkermon",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(0),
            // Link the whole battle Digimon iid 3 onto host iid 1 (NEW-1 Battle link source).
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::LinkCardWithPayment {
                                host: ctx.game.test_reference(1),
                                source: crate::LinkCardSourceData::Battle {
                                    iid: ctx.game.test_reference(3),
                                },
                                payment: Payment::WithoutPaying,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LK4, &OPP, &LINKER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-033"], &[]));
        g.players[0].battle.push(inst(2, &["T-LINKER"], &[]));
        g.players[0].battle.push(inst(3, &["T-LK4"], &[]));
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended when Maneuvermon got linked"
        );
    }

    #[test]
    fn native_inherited_unsuspend_can_be_declined() {
        let registry = crate::card_registry();
        for player in 0..2 {
            let opponent = 1 - player;
            let mut game = Game::new();
            game.turn = player;
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = if player == 0 { 10 } else { -10 };
            game.next_iid = 100;
            for seat in 0..2 {
                game.players[seat].deck = vec!["ST1-03".into(); 12];
                game.players[seat].security = vec!["ST1-03".into(); 2];
            }
            game.players[player]
                .battle
                .push(Instance::new(1, vec!["EX11-033".into(), "BT1-082".into()]));
            game.players[opponent]
                .battle
                .push(Instance::new(10, vec!["ST1-03".into()]).with_suspended(true));

            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10),
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.decision().map(|decision| decision.prompt.intent),
                Some(crate::PickIntent::MayActivate)
            );
            assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
            let state = engine.committed();
            assert!(
                state.players[player]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .is_some_and(|instance| instance.suspended)
            );
            assert!(
                state.players[opponent]
                    .battle
                    .iter()
                    .all(|instance| instance.iid != 10)
            );
        }
    }
}
