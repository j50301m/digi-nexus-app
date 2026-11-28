//! BT19-031 Starmons（スターモンズ） — Digimon / Yellow·Red / Lv.3 / DP 1000 / play 4 / Rookie / Data /
//!   [Major]·[Xros Heart].
//! Digivolve: Yellow Lv.2: Cost 1 / Red Lv.2: Cost 1 (the two single-colour OR lines of the printed
//!   "Yellow/Red" cost-area requirement, §4-24 — NEVER one `&[Yellow,Red]` AND line). PLUS
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Xros Heart] trait: Cost 0.
//! [Effect]
//!   ＜Decoy ([Xros Heart] trait)＞
//!   [On Deletion] You may play 1 [ShootingStarmon] from under your Tamers without paying the cost.
//!   Then, place 1 [Starmons] and 1 [Pickmons] from your trash as that Digimon's bottom digivolution
//!   cards.
//! [Inherited] [When Attacking] [Once Per Turn] If this Digimon has the [Xros Heart] trait, 1 of your
//!   opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A: Q3088 — for the [On Deletion] placement, if you have only one of [Starmons]/[Pickmons] in the
//!   trash, you may still place the one you have.
//!
//! - effect[1] inherited `[When Attacking][Once Per Turn]`: when the CARRIER attacks AND its top has
//!   the [Xros Heart] trait, 1 opponent Digimon gets -2000 DP for the turn (empty board ⇒ skip).
//!
//! References: §16-18.

use crate::card_query::catalog::bt19_031 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_031::ATK_DEBUFF;
use crate::decision::prompt::catalog::bt19_031::PLACE_PICKMONS_PICK;
use crate::decision::prompt::catalog::bt19_031::PLACE_STARMONS_PICK;
use crate::decision::prompt::catalog::bt19_031::PLAY_SS_GATE;
use crate::decision::prompt::catalog::bt19_031::PLAY_SS_PICK;

/// §2-3-1-2: pick 1 trash card of player `p` NAMED `needle` (a mandatory do-what-you-can pick:
/// forced when exactly one, skipped — `None` — when absent). Returns the chosen TRASH index.
/// Both names this card places are printed as bare brackets, so a card merely HOLDING one of them
/// is not a candidate.
fn pick_trash_named(
    ctx: &Ctx,
    p: Pid,
    needle: &crate::NameRef,
    prompt: &PromptRef,
) -> Result<Option<usize>, NeedDecision> {
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| needle.matches(&d)))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(None);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let chosen = ctx.pick_from_cards_prompt(opts, 1, 1, prompt)?;
    Ok(chosen.first().and_then(|&j| cands.get(j)).map(|(i, _)| *i))
}

// [On Deletion]: play 1 [ShootingStarmon] from under a Tamer free, then place 1 [Starmons] + 1
// [Pickmons] from trash under that Digimon as its bottom digivolution cards.
fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // [ShootingStarmon] stored UNDER a face-up Tamer (a card below the Tamer top).
    let mut ss_cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for inst in ctx.game.battle(p) {
        let tamer_top =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        if !tamer_top {
            continue;
        }
        for (idx, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if query::NAME_EXACT_1.matches(&d) {
                ss_cands.push((inst.iid(), idx, source_id.to_string()));
            }
        }
    }
    // "you may play 1 …" — no candidate / declined ⇒ the whole clause does nothing ("that Digimon"
    // never enters, so there is nowhere to place the trash cards).
    if ss_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_SS_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::UnderTamer,
                ctx.choose_under_locations_prompt(
                    &ss_cands
                        .iter()
                        .map(|&(ref host, position, _)| (host.clone(), position))
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &PLAY_SS_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        // "That Digimon" is the instance the play reported; a play the lock barred reports none, and
        // there is no "that Digimon" to place under.
        Ok(Outcome::then_sequence(
            vec![Op::PlayUnderTamerCardAsDigimon { card }],
            move |ctx, applied| {
                let Some(host) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing); // the play was blocked — there is no "that Digimon"
                };
                // "Then, place 1 [Starmons] and 1 [Pickmons] from your trash …" — two mandatory
                // do-what-you-can picks (Q3088: place whichever you have) over the LIVE trash, so the
                // indices `PlaceTrashCardsUnder` removes (high→low) are the ones the player saw.
                let mut trash_indices: Vec<usize> = Vec::new();
                if let Some(i) = pick_trash_named(
                    ctx,
                    p,
                    &crate::card_query::catalog::bt19_031::NAME_EXACT_2,
                    &PLACE_STARMONS_PICK,
                )? {
                    trash_indices.push(i);
                }
                if let Some(i) = pick_trash_named(
                    ctx,
                    p,
                    &crate::card_query::catalog::bt19_031::NAME_EXACT_3,
                    &PLACE_PICKMONS_PICK,
                )? {
                    trash_indices.push(i);
                }
                if trash_indices.is_empty() {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
                    order: PlacementOrder::Choose,
                    player: p,
                    host,
                    indices: trash_indices,
                    below_top: false,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

// Inherited [When Attacking][Once Per Turn]: if the CARRIER has the [Xros Heart] trait, 1 opponent
// Digimon gets -2000 DP for the turn.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing); // self-trigger
    }
    if !top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| crate::card_query::catalog::bt19_031::TRAIT_EXACT_1.matches(&d))
    {
        return Ok(Outcome::Nothing); // "If this Digimon has the [Xros Heart] trait"
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &ATK_DEBUFF)? {
            Some(t) => Outcome::Sequence(vec![Op::ModifyDp {
                iid: t,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT19-031",
    name: "スターモンズ",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[Xros Heart] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAJOR, crate::TypeTrait::XROS_HEART],
    properties: &[Property::Decoy {
        colors: &[],
        traits: &["クロスハート"],
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If this Digimon has the [Xros Heart] trait, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]このデジモンが特徴に「クロスハート」を持つなら、ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］若此數碼寶貝擁有「Xros Heart」特徵，在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]若此数码宝贝拥有“Xros Heart”特征，则直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [ShootingStarmon] from under your Tamers without paying the cost. Then, place 1 [Starmons] and 1 [Pickmons] from your trash as that Digimon's bottom digivolution cards.",
                "【消滅時】自分のテイマーの下から、「シューティングスターモン」1枚をコストを支払わずに登場できる。その後、自分のトラッシュの「スターモンズ」と「ピックモンズ」1枚ずつをそのデジモンの進化元の下に置く。",
                "【消滅時】從我方馴獸師下面，1張「流星獸」不需耗費消耗值即可登場。之後，將我方廢卡區中的「星星獸軍團」和「撥片獸軍團」各1張放置在該數碼寶貝的進化元下面。",
                "【消灭时】可以从我方驯兽师的下方，不支付费用登场1张“流星兽”。此后，将我方废弃区中的1张“星星兽S”和1张“拨片兽S”置于该数码宝贝的进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SHOOTING: CardDef = CardDef {
        number: "T-SS",
        name: "シューティングスターモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SUPER_MAJOR, crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static STARMONS_TR: CardDef = CardDef {
        number: "T-STAR",
        name: "スターモンズ",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PICKMONS_TR: CardDef = CardDef {
        number: "T-PICK",
        name: "ピックモンズ",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes iid 1 (drives the [On Deletion]).
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn decoy_property_present() {
        assert!(CARD.properties.iter().any(
            |p| matches!(p, Property::Decoy { traits, .. } if traits.contains(&"クロスハート"))
        ));
    }

    #[test]
    fn dual_digivolve_lines_are_single_colour() {
        // §4-24: the Yellow/Red requirement is two SEPARATE single-colour lines (never `&[Y,R]`).
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(2) && r.cost == 1)
        );
        // Special trait line: Lv.2 w/[Xros Heart], cost 0, colour-agnostic.
        assert!(CARD.digivolve.iter().any(|r| {
            r.colors.is_empty() && r.level == Some(2) && r.cost == 0 && r.traits == ["クロスハート"]
        }));
    }

    // [On Deletion]: an opponent effect deletes Starmons → play ShootingStarmon from under the Tamer,
    // then place the trash [Starmons] and [Pickmons] under it.
    #[test]
    fn on_deletion_plays_shootingstarmon_and_places_under() {
        let reg = Registry::new(vec![
            &CARD,
            &TAMER,
            &SHOOTING,
            &STARMONS_TR,
            &PICKMONS_TR,
            &OPP_DELETE,
        ]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (they use the delete Option)
        g.phase = Phase::Main;
        g.turn_count = 4;
        // memory in p1's favour (0) so p1's turn stays — a +memory flips to p0's turn after the
        // option, and p0's empty deck would deck-out on the start-of-turn draw.
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-031"])); // Starmons, the deletion target
        g.players[0].battle.push(inst(2, &["T-SS", "T-TAM"])); // ShootingStarmon UNDER the Tamer
        g.players[0].trash = vec!["T-STAR".into(), "T-PICK".into()];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // ShootingStarmon entered the field as a fresh Digimon — it is the stack TOP (`last`), with the
        // placed [Starmons]/[Pickmons] as its bottom digivolution cards beneath it.
        let ss = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-SS"))
            .expect("ShootingStarmon played");
        // Its bottom digivolution cards are the placed [Starmons] and [Pickmons].
        assert!(
            ss.stack().iter().any(|x| x == "T-STAR"),
            "Starmons placed under"
        );
        assert!(
            ss.stack().iter().any(|x| x == "T-PICK"),
            "Pickmons placed under"
        );
        assert_eq!(
            ss.stack_top().map(String::as_str),
            Some("T-SS"),
            "ShootingStarmon is the top"
        );
        // The Tamer no longer carries ShootingStarmon.
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert_eq!(tamer.stack().len(), 1);
        // Both trash cards left the trash.
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|x| x == "T-STAR" || x == "T-PICK")
        );
    }

    // [On Deletion] declined: nothing is played or placed.
    #[test]
    fn on_deletion_declined_does_nothing() {
        let reg = Registry::new(vec![&CARD, &TAMER, &SHOOTING, &STARMONS_TR, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        // memory in p1's favour (0) so p1's turn stays — a +memory flips to p0's turn after the
        // option, and p0's empty deck would deck-out on the start-of-turn draw.
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-031"]));
        g.players[0].battle.push(inst(2, &["T-SS", "T-TAM"]));
        g.players[0].trash = vec!["T-STAR".into()];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the "you may play"
        }
        let c = e.committed();
        // No instance has ShootingStarmon as its TOP (`last`) — it was never played; it stays buried
        // under the Tamer (where it is the stack BOTTOM, not a played Digimon's top).
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SS")),
            "ShootingStarmon stayed under the Tamer"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-STAR"),
            "Starmons stayed in trash"
        );
    }

    // Inherited [When Attacking][OPT]: the carrier (with [Xros Heart]) attacks → 1 opp Digimon -2000.
    #[test]
    fn inherited_debuffs_when_carrier_has_xros_heart() {
        // Carrier top = ShootingStarmon ([Xros Heart]); Starmons buried so its inherited box is live.
        let reg = Registry::new(vec![&CARD, &SHOOTING, &OPP, &STARMONS_TR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-031", "T-SS"])); // top ShootingStarmon, Starmons under
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        g.players[1].security = vec![SecCard::down("T-STAR".into())]; // a low-DP (1000) security Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            3000,
            "5000 - 2000 from the inherited [When Attacking]"
        );
    }

    // Blocked step 1: the §15-1-3 turn flag stops the play from under the Tamer, so no
    // Digimon enters. "That Digimon" never exists — the trash cards are not placed anywhere, and the
    // player is never asked which ones to place.
    #[test]
    fn a_blocked_play_places_nothing() {
        let reg = Registry::new(vec![
            &CARD,
            &TAMER,
            &SHOOTING,
            &STARMONS_TR,
            &PICKMONS_TR,
            &OPP_DELETE,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.cant_play_digimon_by_effect = Some(0); // §15-1-3: this play can't happen
        g.players[0].battle.push(inst(1, &["BT19-031"]));
        g.players[0].battle.push(inst(2, &["T-SS", "T-TAM"]));
        g.players[0].trash = vec!["T-STAR".into(), "T-PICK".into()];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert_eq!(
            tamer.stack().len(),
            2,
            "the play lock held: ShootingStarmon stayed under the Tamer, got {:?}",
            tamer.stack()
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-STAR")
                && c.players[0].trash.iter().any(|x| x == "T-PICK"),
            "nothing entered, so nothing was placed under anybody: {:?}",
            c.players[0].trash
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| !i.stack().iter().any(|x| x == "T-STAR" || x == "T-PICK")),
            "no instance on the board received the trash cards"
        );
    }

    /// §2-3-1-2: 「「スターモンズ」と「ピックモンズ」1枚ずつ」 — both bare, so a card that merely
    /// HOLDS the name is not a candidate for the placement.
    #[test]
    fn a_lookalike_in_the_trash_is_not_placed() {
        static STARMONS_LOOKALIKE: CardDef = CardDef {
            number: "T-STAR2",
            name: "スターモンズ2",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &TAMER,
            &SHOOTING,
            &STARMONS_LOOKALIKE,
            &PICKMONS_TR,
            &OPP_DELETE,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-031"]));
        g.players[0].battle.push(inst(2, &["T-SS", "T-TAM"]));
        g.players[0].trash = vec!["T-STAR2".into(), "T-PICK".into()];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let ss = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-SS"))
            .expect("ShootingStarmon played");
        assert!(
            !ss.stack().iter().any(|x| x == "T-STAR2"),
            "[Starmons2] holds the name but is not [Starmons], got {:?}",
            ss.stack()
        );
        assert!(
            ss.stack().iter().any(|x| x == "T-PICK"),
            "the real [Pickmons] still went under, got {:?}",
            ss.stack()
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-STAR2"),
            "the lookalike stayed in the trash"
        );
    }
}
