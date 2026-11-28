//! EX6-016 Salamon（プロットモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine / [Mammal].
//! Digivolve: Yellow/Purple Lv.2: Cost 0 (§4-24 two single-colour OR lines — Yellow Lv.2 cost 0 /
//!   Purple Lv.2 cost 0).
//! [Effect]
//!   [Start of Your Main Phase] If you have a purple Digimon or Tamer, gain 1 memory.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_016::DEBUFF_TARGET;

/// Whether `controller` has any purple Digimon OR purple Tamer in their battle area — the
/// "[Start of Your Main Phase] if you have a purple Digimon or Tamer" gate. A Tamer sits in the
/// battle zone (not a `Filter::your_digimon`), so scan the raw battle instances by their EFFECTIVE
/// colours (a card-info override / AddColor is honoured).
fn has_purple_digimon_or_tamer(ctx: &Ctx) -> bool {
    let p = ctx.controller;
    {
        ctx.game.battle(p).any(|inst| {
            let top_is_field_card = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer());
            top_is_field_card
                && ctx
                    .game
                    .effective_colors(ctx.registry, &inst.iid())
                    .contains(&Color::Purple)
        })
    }
}

/// `[Start of Your Main Phase]`: if you have a purple Digimon or Tamer, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if !has_purple_digimon_or_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// Inherited `[When Attacking][OPT]`: 1 of the opponent's Digimon gets -2000 DP for the turn
/// (mandatory when a target exists).
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_TARGET)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX6-016",
    name: "プロットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL],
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
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have a purple Digimon or Tamer, gain 1 memory.",
                "【自分のメインフェイズ開始時】紫の自分のデジモン/テイマーがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方紫色數碼寶貝/馴獸師，記憶體+1。",
                "【我方的主要阶段开始时】若我方的场上存在紫色数码宝贝/驯兽师，则内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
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

    static PURPLE_DIGI: CardDef = CardDef {
        number: "T-PURP",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURPLE_TAMER: CardDef = CardDef {
        number: "T-PTAM",
        name: "Purpletamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static YELLOW_DIGI: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn breeding_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        g
    }

    // [Start of Your Main Phase]: a purple Digimon in play → gain 1 memory at the Main-phase start.
    #[test]
    fn gains_memory_with_purple_digimon() {
        let reg = Registry::new(vec![&CARD, &PURPLE_DIGI]);
        let mut g = breeding_game();
        g.players[0].battle.push(inst(1, &["EX6-016"]));
        g.players[0].battle.push(inst(2, &["T-PURP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "gained 1 memory");
    }

    // A purple TAMER (in the battle zone, not a Digimon) also satisfies the gate.
    #[test]
    fn gains_memory_with_purple_tamer() {
        let reg = Registry::new(vec![&CARD, &PURPLE_TAMER]);
        let mut g = breeding_game();
        g.players[0].battle.push(inst(1, &["EX6-016"]));
        g.players[0].battle.push(inst(2, &["T-PTAM"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "a purple Tamer counts");
    }

    // No purple card in play → no memory gain.
    #[test]
    fn no_gain_without_purple() {
        let reg = Registry::new(vec![&CARD, &YELLOW_DIGI]);
        let mut g = breeding_game();
        g.players[0].battle.push(inst(1, &["EX6-016"]));
        g.players[0].battle.push(inst(2, &["T-YEL"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "no purple → no gain");
    }

    // Inherited [When Attacking][OPT]: buried under a host that attacks → 1 opponent Digimon -2000.
    #[test]
    fn inherited_debuffs_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &YELLOW_DIGI, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-016", "T-YEL"])); // Salamon buried → inherited live
        let mut foe = inst(9, &["T-FOE"]);
        foe.suspended = true; // §11-2-7-1: only a suspended opponent Digimon is a legal attack target
        g.players[1].battle.push(foe);
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![9]));
        }
        let c = e.committed();
        // The foe was 5000 DP; -2000 → 3000. It survives a battle vs the 2000 DP host, so it stays,
        // but the debuff is the observable: assert via effective_dp.
        let foe = c.players[1].battle.iter().find(|i| i.iid == 9);
        if let Some(f) = foe {
            assert_eq!(
                crate::effective_dp(c, &reg, f.iid),
                3000,
                "opponent Digimon got -2000 DP for the turn"
            );
        }
    }
}
