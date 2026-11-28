//! BT7-028 KingWhamon（キングホエーモン） — Blue Digimon, Lv.6, DP 11000, play cost 12, Mega, [Sea Animal], Vaccine.
//! Digivolve: Blue Lv.5: Cost 4.
//! Effect: [When Attacking] You may play 1 level 3 Digimon card or 1 [Whamon] from this Digimon's
//!         digivolution cards as another Digimon without paying its memory cost.
//!         [Your Turn] When you play a Digimon from one of your Digimon's digivolution cards, return 1
//!         of your opponent's level 4 or lower Digimon to its owner's hand. Trash all of the
//!         digivolution cards of that Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1548, §4-7-8, §8-1-2-7.

use crate::card_query::catalog::bt7_028 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_028::PLAY_UNDER_GATE;
use crate::decision::prompt::catalog::bt7_028::PLAY_UNDER_PICK;
use crate::decision::prompt::catalog::bt7_028::RETURN_PICK;

fn when_attacking_play_under(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // Under-cards that are a Lv.3 Digimon OR a [Whamon] (name-exact, any level) — an OR predicate.
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| {
            (d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(3))
                || query::NAME_EXACT_1.matches(d)
        })
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    // Optional "you may" — gated yes/no first (skip the whole clause if no eligible under-card).
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_UNDER_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_UNDER_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn on_play_from_under_return_foe(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // "When YOU play a Digimon from one of your Digimon's digivolution cards" — the effect-driven play
    // broadcast, own side (`PlayedByEffect` is already Digimon-scoped).
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts {
            player, from_zone, ..
        } = play.receipt();
        if player != ctx.controller {
            return false;
        }
        // "from one of your Digimon's digivolution cards": only a from-under play qualifies.
        if from_zone != Some(PlayedFrom::DigivolutionCards) {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    // "return 1 of your opponent's level 4 or lower Digimon to its owner's hand."
    let targets = ctx.all_digimons(Filter::opponent_digimon().max_level(4));
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &RETURN_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    // §4-7-8: ReturnToHand of the top ALSO trashes its digivolution + link cards.
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-028",
    name: "キングホエーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::SEA_ANIMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may play 1 level 3 Digimon card or 1 [Whamon] from this Digimon's digivolution cards as another Digimon without paying its memory cost.",
                "【アタック時】このデジモンの進化元のLv.3のデジモンカード1枚か「ホエーモン」1枚を、コストを支払わずに別のデジモンとして登場できる。",
                "【攻擊時】此數碼寶貝的進化元中的1張Lv.3數碼寶貝卡或1張「巨鯨獸」，可不耗費消耗值並作為新的數碼寶貝登場。",
                "【攻击时】可以将此数码宝贝的进化源中1张Lv.3的数码宝贝卡牌或“巨鲸兽”，不支付费用作为另1只数码宝贝登场。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play a Digimon from one of your Digimon's digivolution cards, return 1 of your opponent's level 4 or lower Digimon to its owner's hand. Trash all of the digivolution cards of that Digimon.",
                "【自分のターン】自分のデジモンの進化元からデジモンが登場したとき、Lv.4以下の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
                "【我方回合】數碼寶貝從我方數碼寶貝的進化元登場時，將對方1隻Lv.4以下的數碼寶貝放回手牌。廢除該數碼寶貝持有的進化元卡。",
                "【我方的回合】当数码宝贝从我方数码宝贝的进化源中登场时，将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。丢弃该数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_play_under(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_from_under_return_foe(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-FOE4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-FOE5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking] box 1 plays a Lv.3 under-card for free → that play (an effect play) triggers
    // box 2 [Your Turn] → return a ≤Lv4 opponent Digimon (its digivolution cards trashed §4-7-8). The
    // printed combo: box 1 feeds box 2.
    #[test]
    fn attacking_plays_lv3_under_then_box2_returns_le4_foe() {
        let reg = Registry::new(vec![&CARD, &LV3, &SRC5, &FOE4, &FOE5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        // KingWhamon (iid 1) over a Lv.3 digivolution card. Attack the player to fire [When Attacking].
        g.players[0]
            .battle
            .push(inst(1, &["T-LV3", "BT7-028"], false));
        // Opp Lv.4 (a box-2 target) with a digivolution card to verify §4-7-8 trash; opp Lv.5 (no match).
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FOE4"], false));
        g.players[1].battle.push(inst(11, &["T-FOE5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Lv.3 under-card
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "≤Lv4 targetable, Lv.5 not"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The Lv.3 under-card became its own fresh Digimon.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-LV3".to_string()]),
            "Lv.3 under-card played as a new Digimon"
        );
        // box 2: the Lv.4 opponent returned to hand, its digivolution card trashed.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 foe returned to hand"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "its digivolution card trashed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 foe survives"
        );
    }

    // (the fix itself): an effect play from the TRASH is not "from one of your Digimon's
    // digivolution cards" — box 2 must NOT fire.
    #[test]
    fn effect_play_from_trash_does_not_fire_box2() {
        // A driver whose [Main] effect-plays the first TRASH card for free.
        static TRASH_PLAYER: CardDef = CardDef {
            number: "T-TPLAYER",
            name: "Trashplayermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                player: ctx.controller,
                                zone: Zone::Trash,
                                index: 0,
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                then_grant: None,
                                enters_suspended: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV3, &TRASH_PLAYER, &FOE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        // KingWhamon on the field (box 2 live) + the driver; a Lv.3 Digimon in the trash.
        g.players[0].battle.push(inst(1, &["BT7-028"], false));
        g.players[0].battle.push(inst(2, &["T-TPLAYER"], false));
        g.players[0].trash = vec!["T-LV3".into()];
        g.players[1].battle.push(inst(10, &["T-FOE4"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-LV3".to_string()]),
            "the trash card was effect-played"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "a trash-sourced effect play is not 'from digivolution cards' — foe stays"
        );
    }

    // box 2 is [Your Turn]-gated: declining box 1 (no from-under play) → box 2 never fires.
    #[test]
    fn declining_box1_does_not_fire_box2() {
        let reg = Registry::new(vec![&CARD, &LV3, &FOE4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-LV3", "BT7-028"], false));
        g.players[1].battle.push(inst(10, &["T-FOE4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        // Decline box 1's gate → no from-under play → box 2 never triggers.
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Bool(false));
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        // The ≤Lv4 opponent is untouched (box 2 did not fire).
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "box 2 did not fire — foe stays"
        );
    }
}
