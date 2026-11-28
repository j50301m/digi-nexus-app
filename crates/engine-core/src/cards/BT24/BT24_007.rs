//! BT24-007 Tsunomon（ツノモン） — Digi-Egg / Purple / Lv.2 / In-Training / [Lesser]/[Titan]/[TS].
//! Digivolve: (none — Digi-Egg)
//! [Effect] (none)
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When level 4 or higher Digimon cards with the [Demon] or [Titan]
//!     trait are trashed from your hand, you may play 1 of them with the play cost reduced by 2.
//! [Security] (none)
//!
//! - M2: the reactor reads `Event::HandTrashedByEffect { player, cards }` — the JUST-trashed
//!   batch — and offers to play 1 of THEM (never scanning the whole trash; an older resident copy of
//!   the same card that was already in the trash must NOT be a candidate). It filters the batch to
//!   "level 4 or higher Digimon cards with the [Demon] or [Titan] trait", locates the chosen card in
//!   the trash by its most-recent (batch) position, and plays it via
//!   `Op::PlayCardFromZone { zone: Trash, discount: 2 }` (the ST17 discount field, floored at 0).
//! - `[Your Turn]` gate: `ctx.game.turn() == ctx.controller`. `[Once Per Turn]` = `once_per_turn: true`.
//!   Single optional "you may" → labeled yes/no gate, then a mandatory labeled pick.
//! - Inherited box on a Digi-Egg: `ActiveAt::Inherited`, live while this egg is a digivolution card
//!   (§15-3). `scan_instance_for_when` enqueues it against `When::HandTrashedByEffect`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_007::PLAY_GATE;
use crate::decision::prompt::catalog::bt24_007::PLAY_PICK;

/// "level 4 or higher Digimon card with the [Demon] or [Titan] trait".
fn is_lv4_demon_or_titan_digimon(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.printed_level().matches(|lv| lv >= 4)
        && (crate::card_query::catalog::bt24_007::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt24_007::TRAIT_EXACT_2.matches(&d))
}

/// Inherited `[Your Turn][OPT]`: when a batch of your hand cards is effect-trashed, you may play 1
/// of the just-trashed level 4+ [Demon]/[Titan] Digimon with its play cost reduced by 2.
fn hand_trashed_play_one(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::HandTrashedByEffect { player, cards } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing); // "trashed from YOUR hand"
    }
    // Candidates = the qualifying cards IN THIS BATCH (Q: "play 1 of THEM"), deduplicated by id for
    // the pick prompt but resolved back to a real trash slot below.
    let batch: Vec<CardId> = cards
        .iter()
        .filter(|c| {
            ctx.registry
                .get(c)
                .is_some_and(is_lv4_demon_or_titan_digimon)
        })
        .cloned()
        .collect();
    if batch.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let Some(&pos) = ctx
            .for_play(
                *player,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(batch.clone(), 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(chosen) = batch.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        // Locate the chosen card in the trash by its MOST-RECENT slot: `Op::TrashFromHand` PUSHES the
        // batch to the end of the trash, so a `rposition` finds THIS batch's copy, not an older resident
        // of the same id.
        let Some(index) = ctx.game.trash(*player).iter().rposition(|c| c == chosen) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: *player,
            zone: Zone::Trash,
            index,
            payment: Payment::PrintedCost { discount: 2 }, // "with the play cost reduced by 2"
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-007",
    name: "ツノモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When level 4 or higher Digimon cards with the [Demon] or [Titan] trait are trashed from your hand, you may play 1 of them with the play cost reduced by 2.",
            "【自分のターン】[ターンに1回]自分の手札から、特徴に「鬼人型」/「タイタン族」を持つLv.4以上のデジモンカードが破棄されたとき、そのデジモンカード1枚を支払う登場コスト-2で登場できる。",
            "【我方回合】［每回合1次］從我方手牌中，擁有「鬼人型」/「泰坦族」特徵Lv.4以上的數碼寶貝卡被廢除時，1張該數碼寶貝卡耗費登場消耗值-2即可登場 。",
            "【我方的回合】[每回合1次]当从我方的手牌中，丢弃拥有“鬼人型”/“泰坦族”特征且Lv.4或更高等级的数码宝贝卡牌时，可以以需支付的登场费用-2登场其中1张数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::HandTrashedByEffect,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| hand_trashed_play_one(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A level-5 [Titan] Digimon (a qualifying batch target).
    static TITAN5: CardDef = CardDef {
        number: "T-TITAN5",
        name: "Titanfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TITAN],
        ..CardDef::EMPTY
    };
    // A level-3 [Demon] Digimon — too low a level, must NOT qualify.
    static DEMON3: CardDef = CardDef {
        number: "T-DEMON3",
        name: "Demonthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DEMON],
        ..CardDef::EMPTY
    };
    // The host Digimon that Tsunomon sits under (its top card while the egg is a dvc).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An effect-Option that trashes hand[0]+hand[1] as a single batch, firing the reactor.
    fn trasher_main(_ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashFromHand {
                player: 0,
                indices: vec![0, 1],
            },
        ]))
    }
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trasher_main(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited [Your Turn][OPT]: an effect trashes a level-5 [Titan] + a level-3 [Demon] from hand;
    // only the [Titan] qualifies → play it from trash with play cost reduced by 2.
    #[test]
    fn plays_a_batch_titan_from_trash_discounted() {
        let reg = Registry::new(vec![&CARD, &TITAN5, &DEMON3, &HOST, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        // Tsunomon buried under a host so its inherited box is live in the battle area.
        g.players[0].battle.push(inst(1, &["BT24-007", "T-HOST"]));
        // Use the Option to trash hand[0]+hand[1] (Titan5, Demon3); the Option itself is hand[2].
        g.players[0].hand = vec!["T-TITAN5".into(), "T-DEMON3".into(), "T-TRASH".into()];
        // An OLDER resident copy of the same Titan in the trash — the reactor must NOT count it.
        g.players[0].trash = vec!["T-TITAN5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The level-5 Titan entered the battle area (2 instances: the host + the freshly played Titan).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TITAN5")),
            "the batch [Titan] was played from the trash"
        );
        // The play cost was 7 - 2 = 5 (memory 10 → 10 - 5 = 5, before it flips at end of turn).
        assert_eq!(c.memory, 5, "played for the discounted cost of 5 (7 - 2)");
        // Exactly ONE Titan left the trash (the batch copy); the older resident stays.
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| *x == "T-TITAN5")
                .count(),
            1,
            "only the batch copy was played; the older trash resident remains"
        );
        // The level-3 Demon (too low) stayed trashed (was never a candidate).
        assert!(c.players[0].trash.iter().any(|x| x == "T-DEMON3"));
    }
}
