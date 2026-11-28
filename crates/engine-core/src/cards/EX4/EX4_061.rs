//! EX4-061 Matt Ishida & Tai Kamiya（石田ヤマト＆八神太一） — Tamer / Blue·Red / play cost 4.
//! [Effect]
//!   [Your Turn] When you play [Gabumon] or [Agumon], by suspending this Tamer, gain 1 memory.
//!   [Your Turn][Once Per Turn] When one of your Digimon digivolves, if you have 1 or fewer Digimon,
//!     you may play 1 [Gabumon] if that Digimon has [Greymon] in its name or 1 [Agumon] if it has
//!     [Garurumon] in its name from your hand or trash without paying the cost.
//! [Security] [Security] Play this card without paying the cost.
//! (no official Q&A)
//!
//! - effect[2] `[Security]`: play this Tamer without paying the cost.

use crate::card_query::catalog::ex4_061 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_061::PLAY_GATE;
use crate::decision::prompt::catalog::ex4_061::PLAY_PICK;
use crate::decision::prompt::catalog::ex4_061::SUSPEND_GATE;

fn when_played_gain_memory_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller || ctx.game.turn() != ctx.controller {
            return false; // "[Your Turn] when YOU play"
        }
        // "[Gabumon] or [Agumon]" (name-exact, alias-aware).
        if !(ctx.matches_name(iid, &query::PRINTED_1) || ctx.matches_name(iid, &query::PRINTED_2)) {
            return false;
        }
        true
    })
}

const WHEN_PLAYED_GAIN_MEMORY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: an already-suspended / suspend-locked Tamer can't pay the cost.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

fn when_you_digivolve_play(ctx: &ActivationCtx) -> RunResult {
    let Event::Digivolved { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // "if you have 1 or fewer Digimon".
    if ctx.all_digimons(Filter::your_digimon()).len() > 1 {
        return Ok(Outcome::Nothing);
    }
    let greymon = ctx.matches_name(&iid, &query::NAME_CONTAINS_GREYMON);
    let garurumon = ctx.matches_name(&iid, &query::NAME_CONTAINS_GARURUMON);
    if !greymon && !garurumon {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // Candidates: [Gabumon] (when the new form is a [Greymon]) or [Agumon] (when a [Garurumon]) from
    // hand ∪ trash.
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    for zone in [Zone::Hand, Zone::Trash] {
        let cards = match zone {
            Zone::Hand => &ctx.game.own_hand(),
            _ => &ctx.game.trash(p),
        };
        for (i, c) in cards.iter().enumerate() {
            let ok = ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && ((greymon && query::PRINTED_1.matches(&d))
                        || (garurumon && query::PRINTED_2.matches(&d)))
            });
            if ok {
                cands.push((zone, i, c.clone()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let zones: Vec<CardZone> = cands
            .iter()
            .map(|(z, _, _)| match z {
                Zone::Hand => CardZone::Hand,
                Zone::Trash => CardZone::Trash,
                Zone::Security => CardZone::Security,
                Zone::DeckTop | Zone::DeckBottom => CardZone::Deck,
                // Not card collections a pick can draw from; explicit so nothing silently mislabels.
                Zone::EggDeck | Zone::Breeding | Zone::BattleArea => CardZone::Under,
            })
            .collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_zoned_prompt(opts, zones, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((zone, index, _)) = cands.get(pos).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-061",
    name: "石田ヤマト＆八神太一",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Red],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play [Gabumon] or [Agumon], by suspending this Tamer, gain 1 memory.",
                "【自分のターン】自分の「ガブモン」か「アグモン」が登場したとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】我方的「加布獸」或「亞古獸」登場時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方的“加布兽”或“亚古兽”登场时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】［每回合1次］",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your Digimon digivolves, if you have 1 or fewer Digimon, you may play 1 [Gabumon] if that Digimon has [Greymon] in its name or 1 [Agumon] if it has [Garurumon] in its name from your hand or trash without paying the cost.",
                "【自分のターン】[ターンに1回]自分のデジモンが進化したとき、自分のデジモンが1体以下で、そのデジモンが名称に、「グレイモン」を含むなら「ガブモン」1枚を、「ガルルモン」を含むなら「アグモン」1枚を、自分の手札かトラッシュから、コストを支払わずに登場できる。",
                "【我方回合】［每回合1次］我方數碼寶貝進化時，若我方數碼寶貝在1隻以下，且該數碼寶貝的名稱包含「暴龍獸」時，1張「加布獸」從我方的手牌或廢卡區中，不需耗費消耗即可登場；或是該數碼寶貝的名稱包含「加魯魯獸」時，1張「亞古獸」從我方的手牌或廢卡區中，不需耗費消耗即可登場。",
                "【我方的回合】［每回合1次］当我方的数码宝贝进化时，且我方场上的数码宝贝不多于1只，若该数码宝贝的名称中包含“暴龙兽”则选择1张“加布兽”，若该数码宝贝的名称中包含“加鲁鲁兽”则选择1张“亚古兽”，可以从我方的手牌或废弃区中不支付费用登场选择的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(when_played_gain_memory_trigger)),
                stages: &WHEN_PLAYED_GAIN_MEMORY_STAGES,
            },
        ),
        Effect::new(
            When::WhenYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_you_digivolve_play(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GABUMON: CardDef = CardDef {
        number: "T-GABU",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Greymon] in hand that a Lv.3 red source digivolves into.
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] playing [Agumon] → suspend the Tamer to gain 1 memory.
    // A plain attacker whose security check reveals the Tamer below.
    static SEC_ATK: CardDef = CardDef {
        number: "T-SATK",
        name: "Secattackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [Security] (effect index 2): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &SEC_ATK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[1].battle.push(inst(9, &["T-SATK"]));
        g.players[0].deck = vec!["T-SATK".into(); 3];
        g.players[0].security = vec![SecCard::down("EX4-061".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-061")),
            "Yuu Inui & Ryouma Mogami entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
    }

    #[test]
    fn playing_agumon_suspends_tamer_for_memory() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX4-061"])); // the Tamer
        g.players[0].hand = vec!["T-AGU".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
        // Agumon play cost 3 (5→2) then +1 memory → 3.
        assert_eq!(c.memory, before - 3 + 1);
    }

    // [Your Turn][OPT] a [Greymon] digivolve with ≤1 Digimon → may play [Gabumon] from hand for free.
    #[test]
    fn greymon_digivolve_plays_gabumon() {
        let reg = Registry::new(vec![&CARD, &GABUMON, &AGUMON, &GREYMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX4-061"])); // Tamer
        g.players[0].battle.push(inst(2, &["T-AGU"])); // a red Lv.3 source (the sole Digimon)
        g.players[0].hand = vec!["T-GREY".into(), "T-GABU".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        // Digivolve Agumon → Greymon (hand idx 0) → the Tamer's box may play a Gabumon.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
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
                .any(|i| i.stack() == vec!["T-GABU".to_string()]),
            "[Gabumon] was played for free after the [Greymon] digivolve"
        );
    }
}
