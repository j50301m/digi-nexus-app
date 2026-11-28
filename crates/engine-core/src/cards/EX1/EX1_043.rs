//! EX1-043 HerculesKabuterimon（ヘラクルカブテリモン） — Digimon / Green / Lv.6 / DP 12000 / play 12 / Mega / Vaccine / [Insectoid].
//!   Digivolve: Green Lv.5: Cost 4.
//! Effect: [Your Turn][Once Per Turn] When one of your Digimon with [Insectoid] or [Ancient Insect]
//!         in its traits deletes an opponent's Digimon in battle and survives, you may unsuspend
//!         this Digimon.
//!         [Your Turn] For each Digimon card with [Insectoid] in its traits in this Digimon's
//!         digivolution cards, it gets +1000 DP.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q3230 — the unsuspend triggers off ANY of your Digimon with [Insectoid]/[Ancient Insect]
//!        winning the battle, including this Digimon itself.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_043::UNSUSPEND_GATE;

fn on_insect_ally_wins(ctx: &ActivationCtx) -> RunResult {
    // [Your Turn] only.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::WonBattle { winner, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // "one of your Digimon with [Insectoid] or [Ancient Insect] in its traits" — the NEW-9 sweep
    // scopes the event to the winner controller's own board (Q3230: the winner itself counts).
    let winner_is_insect = top_card_def(ctx.game, ctx.registry, winner.clone()).is_some_and(|d| {
        crate::card_query::catalog::ex1_043::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex1_043::TRAIT_EXACT_2.matches(&d)
    });
    if !winner_is_insect {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}
pub static CARD: CardDef = CardDef {
    number: "EX1-043",
    name: "ヘラクルカブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When one of your Digimon with [Insectoid] or [Ancient Insect] in its traits deletes an opponent's Digimon in battle and survives, you may unsuspend this Digimon.",
            "【自分のターン】［ターンに1回］特徴に「昆虫型」か「古代昆虫型」を持つ自分のデジモンがバトルで相手のデジモンだけを消滅させたとき、このデジモンをアクティブにできる。",
            "【我方回合】［每回合1次］我方擁有「昆蟲型」或「古代昆蟲型」特徵的數碼寶貝在對戰中只消滅對方的數碼寶貝時，此數碼寶貝可置為活動狀態。",
            "【我方的回合】[每回合1次]当我方拥有“昆虫型”或“古代昆虫型”特征的数码宝贝通过战斗仅有对方的数码宝贝被消灭时，可以将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAllyWinsBattle,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_insect_ally_wins(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_under(pctx.self_iid.as_ref()?, |_, d| {
                    d.printed_card_type() == CardType::Digimon
                        && crate::card_query::catalog::ex1_043::TRAIT_EXACT_1.matches(&d)
                })
                .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Insectoid] Digimon card used as a digivolution card (for the DP-count test).
    static INSECT: CardDef = CardDef {
        number: "T-INS",
        name: "Insectmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    // A non-[Insectoid] Digimon card (not counted).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Your Turn]: +1000 per [Insectoid] card in the digivolution cards (the under-cards only, not
    // the HerculesKabuterimon top itself).
    #[test]
    fn dp_scales_with_insectoid_under_cards() {
        let reg = Registry::new(vec![&CARD, &INSECT, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        // Two [Insectoid] under-cards + a plain under-card under HerculesKabuterimon.
        g.players[0]
            .battle
            .push(inst(1, &["T-INS", "T-PLN", "T-INS", "EX1-043"], false));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000 + 2000);
        // [Your Turn] only.
        g.turn = 1;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000);
    }

    // [Your Turn][Once Per Turn]: an [Insectoid] ally (here HerculesKabuterimon itself, Q3230)
    // winning a battle lets it unsuspend itself.
    #[test]
    fn own_insect_win_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &INSECT, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // p0: HerculesKabuterimon (over an [Insectoid] base) attacks (suspending itself), wins the
        // battle, then its [Once Per Turn] box unsuspends it again.
        let mut atk = inst(1, &["T-INS", "EX1-043"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        let mut def = inst(5, &["T-WEAK"], true);
        def.suspended = true;
        g.players[1].battle.push(def);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true)); // yes to unsuspend
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 5),
            "weak defender deleted in battle"
        );
        let herc = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert!(
            !herc.suspended,
            "HerculesKabuterimon unsuspended itself (Q3230)"
        );
    }
}
