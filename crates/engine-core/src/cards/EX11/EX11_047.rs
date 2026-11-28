//! EX11-047 Impmon（インプモン） — Digimon / Purple·Red / Lv.3 / DP 1000 / play cost 3 / Rookie / Virus /
//!   [Evil]/[LIBERATOR].
//! Digivolve: Purple/Red Lv.2: Cost 1 (§4-24 dual-colour = TWO single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] [Yaamon]: Cost 0
//! [Effect]
//!   [Start of Your Main Phase] Trash 1 card in your hand. Then, gain 1 memory.
//! [Inherited Effect]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_047::TRASH_ONE_PICK;

/// `[Start of Your Main Phase]`: trash 1 hand card (mandatory; skipped if the hand is empty), then
/// gain 1 memory (runs regardless — the "Then," sequential idiom).
fn start_of_main(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    let hand_len = ctx.game.own_hand().len();
    if hand_len > 0 {
        let idxs = ctx.pick_zone_cards_for_prompt(
            p,
            p,
            CardZone::Hand,
            CardFilter::any(),
            1,
            1,
            &TRASH_ONE_PICK,
        )?;
        if !idxs.is_empty() {
            ops.push(Op::TrashFromHand {
                player: p,
                indices: idxs,
            });
        }
    }
    ops.push(Op::GainMemory {
        player: p,
        delta: 1,
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-047",
    name: "インプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24: the printed Purple·Red Lv.2 line = two single-colour OR lines (cost 1).
        DigivolveReq {
            colors: &[Color::Purple],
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
        // [Special Digivolution Condition] [Yaamon]: Cost 0 — a bare-bracket EXACT-name line
        // (§2-3-1-2 `name_exact`, alias-aware; colour/level-agnostic).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ヤーモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::EVIL, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Start of Your Main Phase]",
            "【自分のメインフェイズ開始時】",
            "【我方主要階段開始時】",
            "【我方的主要阶段开始时】",
        )),
        text: PromptText::new(
            "[Start of Your Main Phase] Trash 1 card in your hand. Then, gain 1 memory.",
            "【自分のメインフェイズ開始時】自分の手札1枚を破棄する。その後、メモリー+1。",
            "【我方主要階段開始時】廢除我方手牌1張。之後，記憶體+1。",
            "【我方的主要阶段开始时】丢弃我方的1张手牌。此后，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::StartOf(Phase::Main),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| start_of_main(ctx),
        },
    )],
    persistent: &[Persistent {
        // [Inherited][Your Turn] This Digimon gets +2000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Foddermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A Lv.4 top so Impmon's inherited +2000 box is live when buried.
    static TOP4: CardDef = CardDef {
        number: "T-TOP4",
        name: "Top4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing out of Breeding is what opens Main
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [Start of Your Main Phase]: trash 1 hand card, then gain 1 memory.
    #[test]
    fn trashes_one_then_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FODDER, &TOP4]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX11-047"]));
        g.players[0].hand = vec!["T-FOD".into(), "T-TOP4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[Answer::Indices(vec![0])]);
        let c = e.committed();
        assert_eq!(c.phase, Phase::Main);
        assert_eq!(
            c.players[0].trash,
            vec!["T-FOD".to_string()],
            "the chosen hand card was trashed"
        );
        assert_eq!(c.players[0].hand, vec!["T-TOP4".to_string()]);
        assert_eq!(c.memory, 4, "then +1 memory");
    }

    // Empty hand: the trash is skipped (nothing is asked), the memory gain still runs.
    #[test]
    fn empty_hand_still_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FODDER, &TOP4]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX11-047"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        let c = e.committed();
        assert!(c.players[0].trash.is_empty());
        assert_eq!(c.memory, 4, "the 'Then, gain 1 memory' still runs");
    }

    // Inherited [Your Turn] +2000 DP: live while buried under a Lv.4 top on your turn, off on the
    // opponent's turn.
    #[test]
    fn inherited_plus_2000_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &TOP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["EX11-047", "T-TOP4"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 2000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000 + 2000);
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
    }
}
