//! EX7-032 Galemon（ゲイルモン） — Green Digimon, Lv.4, DP 4000, play cost 4, Champion, Data,
//!   [Bird Dragon]/[LIBERATOR].
//! Digivolve: Green Lv.3: Cost 2.
//! [Effect]
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Shoto Kazama] from your hand
//!     without paying the cost.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1
//!     memory.
//! [Security] (none)
//!
//! - effect[0] `[When Digivolving]` (the EX7-009 idiom): count the controller's Tamers (battle
//!   instances whose TOP is a Tamer); if ≤1, offer to play 1 [Shoto Kazama] from hand for free
//!   (`play_one_card_from_zones_gated` — labeled yes/no then mandatory pick, empty candidates skip).
//! - effect[1] inherited `[All Turns][Once Per Turn]` = `When::WhenWinningBattle` with NO turn gate
//!   ([All Turns] — a blocker winning on the opponent's turn also gains memory). Fires only for a
//!   surviving winner (engine-enforced) → `Op::GainMemory { +1 }`.

use crate::card_query::catalog::ex7_032 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_032::PLAY_SHOTO_GATE;

/// "1 [Shoto Kazama]" — a bare-bracket name reference (alias-aware).
fn is_shoto(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// `[When Digivolving]`: if you have 1 or fewer Tamers, you may play 1 [Shoto Kazama] from hand free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let tamer_count = ctx
        .game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count();
    if tamer_count > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_shoto, &PLAY_SHOTO_GATE)
}

/// inherited `[All Turns][Once Per Turn]` `When::WhenWinningBattle`: this Digimon deleted an
/// opponent's Digimon in battle → gain 1 memory. NO turn gate ([All Turns]).
fn inherited_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-032",
    name: "ゲイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BIRD_DRAGON, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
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
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Shoto Kazama] from your hand without paying the cost.",
                "【進化時】自分のテイマーが1体以下なら、自分の手札から、「風真照人」1枚をコストを支払わずに登場できる。",
                "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「風真照人」不需耗費消耗值即可登場。",
                "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“风真照人”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHOTO: CardDef = CardDef {
        number: "T-SHOTO",
        name: "風真照人",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Otamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // A green Lv.3 host to digivolve Galemon onto (its printed Green Lv.3 line, cost 2).
    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 2000 DP attacker — it loses cleanly to the 3000 defender (a tie would delete both, and
    // "deleted your opponent's Digimon in battle" must be tested on a survivor).
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [When Digivolving] with ≤1 Tamer → offer to play [Shoto Kazama] from hand for free.
    #[test]
    fn plays_shoto_with_few_tamers() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &OTHER_TAMER, &GREEN3]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-G3"]));
        g.players[0].hand = vec!["EX7-032".into(), "T-SHOTO".into()];
        g.players[0].deck = vec!["T-G3".into()]; // §8-1-3 draw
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
                .any(|i| i.stack() == vec!["T-SHOTO".to_string()]),
            "[Shoto Kazama] entered the field"
        );
        assert_eq!(c.memory, 8 - 2, "only the digivolution cost 2 was paid");
    }

    // [When Digivolving] with 2 Tamers → the play is gated off (revert-proof for the ≤1 gate).
    #[test]
    fn blocked_by_two_tamers() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &OTHER_TAMER, &GREEN3]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-G3"]));
        g.players[0].battle.push(inst(2, &["T-OT"]));
        g.players[0].battle.push(inst(3, &["T-OT"]));
        g.players[0].hand = vec!["EX7-032".into(), "T-SHOTO".into()];
        g.players[0].deck = vec!["T-G3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(
            e.committed().players[0].hand,
            vec!["T-SHOTO".to_string(), "T-G3".to_string()],
            "Shoto stayed in hand (plus the §8-1-3 draw)"
        );
    }

    // inherited [All Turns]: the memory gain also fires on the OPPONENT's turn (no turn gate) —
    // Galemon is buried under a blocker-less defender that wins the battle it was attacked into.
    #[test]
    fn inherited_gains_memory_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &FOE]);
        let mut g = base_game();
        g.turn = 1; // the OPPONENT's turn
        g.memory = -2;
        // p0's 3000 defender with Galemon buried; p1 attacks with a 2000 that loses outright
        // (a tie would delete both, and the box needs a SURVIVING winner).
        g.players[0].battle.push({
            let mut i = inst(1, &["EX7-032", "T-G3"]);
            i.suspended = true;
            i
        });
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Digimon(1),
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the 3000 attacker lost to the 5000 defender"
        );
        assert_eq!(c.memory, -1, "p0 gained 1 memory on the opponent's turn");
    }
}
