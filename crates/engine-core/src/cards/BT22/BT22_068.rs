//! BT22-068 Agumon (X Antibody)（アグモンX抗体） — Digimon / Purple·Green / Lv.3 / DP 2000 / play 3 / Rookie /
//!   Virus / [Reptile]/[X Antibody].
//! Digivolve: Purple/Green Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Koromon]/[Agumon]: Cost 0.
//! [Effect]
//!   [On Play] [When Digivolving] You may return 1 Digimon card with [Tyrannomon] in its name or the
//!     [Dinosaur] trait from your trash to the hand.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1
//!     memory.
//! [Security] (none)
//! Q&A: Q4928 — the inherited effect can NOT activate if the opponent's Digimon and the carrier are
//!   deleted at the SAME timing (`When::WhenWinningBattle` fires only on the winner's survival, so
//!   this is automatic).
//!
//! - [X Antibody] canonical trait spelling is HYPHENATED "X-Antibody" (the card NAME has a space).
//! - digivolve: "Purple/Green Lv.2 cost 1" = TWO single-colour OR lines (§4-24); the special
//!   condition "[Koromon]/[Agumon]" = two bare-bracket exact-name lines (`name_exact`), cost 0.
//! - effect[0]/[1] SAME body `[On Play]`/`[When Digivolving]`: labeled yes/no gate → pick 1
//!   [Tyrannomon]-name-or-[Dinosaur]-trait Digimon in the trash → `Op::MoveToHand` (BT21-007 idiom).
//! - inherited `[All Turns][OPT]` (`When::WhenWinningBattle`, self): gain 1 memory (BT16-047 idiom).

use crate::card_query::catalog::bt22_068 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_068::RETURN_GATE;
use crate::decision::prompt::catalog::bt22_068::RETURN_PICK;

/// "a Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait".
fn tyrannomon_or_dinosaur(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_CONTAINS_TYRANNOMON.matches(&d)
            || crate::card_query::catalog::bt22_068::TRAIT_EXACT_1.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: you may return 1 matching Digimon from trash to hand.
fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(tyrannomon_or_dinosaur))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&trash_idx) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![trash_idx],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[All Turns][OPT]` (`When::WhenWinningBattle`): this Digimon deleted an opponent's
/// Digimon in battle and survived → gain 1 memory (Q4928: never fires on a mutual deletion).
fn inherited_battle_delete_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-068",
    name: "アグモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Purple, Green]).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Koromon]/[Agumon]: Cost 0 (bare-bracket exact names).
        DigivolveReq {
            name_exact: Some("コロモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("アグモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1 memory.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、メモリー+1。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，記憶體+1。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，内存值+1。",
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
                "[On Play] [When Digivolving] You may return 1 Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait from your trash to the hand.",
                "【登場時】【進化時】自分のトラッシュから、名称に「ティラノモン」を含むか特徴に「恐竜型」を持つデジモンカード1枚を手札に戻せる。",
                "【登場時】【進化時】從我方廢卡區中，可將1張名稱包含「巨龍獸」或擁有「恐龍型」特徵的數碼寶貝卡放回手牌。",
                "【登场时】【进化时】可以从我方的废弃区中，将1张名称中包含“巨龙兽”或拥有“恐龙型”特征的数码宝贝卡牌放回到手牌中。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_battle_delete_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TYRANNO: CardDef = CardDef {
        number: "T-TYR",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: return a [Tyrannomon]-name/[Dinosaur] Digimon from trash to hand.
    #[test]
    fn on_play_returns_matching_from_trash() {
        let reg = Registry::new(vec![&CARD, &TYRANNO, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-068".into()];
        g.players[0].trash = vec!["T-PL".into(), "T-TYR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the only candidate
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TYR"),
            "Tyrannomon returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-TYR"),
            "left the trash"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Agumon (X Antibody) also returns a
    // matching Digimon from the trash to hand.
    #[test]
    fn when_digivolving_returns_matching_from_trash() {
        static SRC: CardDef = CardDef {
            number: "T-SRC",
            name: "Srcmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC, &TYRANNO, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT22-068".into()];
        g.players[0].trash = vec!["T-PL".into(), "T-TYR".into()];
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
            c.players[0].hand.iter().any(|x| x == "T-TYR"),
            "Tyrannomon returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-TYR"),
            "left the trash"
        );
    }

    // Inherited [All Turns][OPT]: winning a battle grants 1 memory.
    #[test]
    fn inherited_gains_memory_on_battle_win() {
        let reg = Registry::new(vec![&CARD, &TYRANNO, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        // A big attacker with BT22-068 buried (its inherited fires); a weak suspended foe.
        g.players[0].battle.push(inst(1, &["BT22-068", "T-TYR"]));
        let mut foe = inst(10, &["T-PL"]);
        foe.suspended = true;
        // Make the attacker win: give it high DP by having it be Tyrannomon (5000) vs Plain (3000).
        g.players[1].battle.push(foe);
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "foe deleted in battle"
        );
        assert_eq!(
            c.memory - before,
            1,
            "+1 memory from the inherited battle-win effect"
        );
    }
}
