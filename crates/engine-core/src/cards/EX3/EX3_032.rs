//! EX3-032 Majiramon（マジラモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Holy Dragon]/[Deva], Data.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: [On Play] 1 of your opponent's Digimon gains ＜Security Attack -2＞ (This Digimon checks 2
//!         fewer security cards) until the end of your opponent's turn. If you have a Digimon with
//!         [Four Sovereigns] in its traits in play, gain 2 memory.
//! Inherited: (none)
//! Security: (none)
//! (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_032::SA_PROMPT;

/// "a Digimon with [Four Sovereigns] in its traits in play" — any battle-area top the controller owns
/// whose effective traits include "Four Sovereigns".
fn has_four_sovereigns_in_play(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| crate::card_query::catalog::ex3_032::TRAIT_EXACT_1.matches(&d))
    })
}

fn on_play(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SA_PROMPT)? {
        return Ok(Outcome::then_sequence(
            vec![Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::SecurityAttack(-2),
                duration: Duration::UntilEndOfOpponentsNextTurn,
            }],
            |ctx, _| gain_for_sovereigns(ctx),
        ));
    }
    gain_for_sovereigns(ctx)
}

fn gain_for_sovereigns(ctx: &Ctx) -> RunResult {
    Ok(if has_four_sovereigns_in_play(ctx) {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX3-032",
    name: "マジラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_DRAGON, crate::TypeTrait::DEVA],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] 1 of your opponent's Digimon gains ＜Security Attack -2＞ (This Digimon checks 2 fewer security cards) until the end of your opponent's turn. If you have a Digimon with [Four Sovereigns] in its traits in play, gain 2 memory.",
            "【登場時】次の相手のターン終了まで、相手のデジモン1体に≪セキュリティアタック-2≫（このデジモンがチェックするセキュリティの枚数-2）を与える。特徴に「四聖獣」を持つ自分のデジモンがいるとき、メモリー+2。",
            "【登場時】在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-2》（此數碼寶貝進行確認安全區的張數-2）。場上存在我方擁有「四聖獸」特徵的數碼寶貝時，記憶體+2。",
            "【登场时】直到下个对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-2》（此数码宝贝判定安防卡牌的张数-2）效果。当我方场上存在拥有“四圣兽”特征的数码宝贝时，内存值+2。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Four Sovereigns] Digimon the controller can have in play.
    static SOVEREIGN: CardDef = CardDef {
        number: "T-SOV",
        name: "チンロンモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::HOLY_DRAGON,
            crate::TypeTrait::FOUR_GREAT_DRAGONS,
            crate::TypeTrait::FOUR_SOVEREIGNS,
        ],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: grant an opponent Digimon ＜Security Attack -2＞ AND (Four Sovereigns in play) gain 2 memory.
    #[test]
    fn grants_security_attack_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPP, &SOVEREIGN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10; // headroom so paying 7 doesn't cross memory / end the turn
        g.next_iid = 30;
        // Controller has a [Four Sovereigns] Digimon in play.
        g.players[0].battle.push(inst(1, &["T-SOV"]));
        g.players[0].hand = vec!["EX3-032".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i
                    .buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Keyword(Kw::SecurityAttack(-2)))),
            "opponent Digimon gained ＜Security Attack -2＞"
        );
        // Cost 7 paid + 2 gained (Four Sovereigns in play): net −5 from before.
        assert_eq!(
            c.memory,
            mem_before - 7 + 2,
            "gained 2 memory for the [Four Sovereigns]"
        );
    }

    // [On Play]: NO [Four Sovereigns] in play → the grant still happens, but NO bonus memory.
    #[test]
    fn no_sovereign_no_bonus_memory() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-032".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory,
            mem_before - 7,
            "no [Four Sovereigns] → no +2 memory (cost 7 only)"
        );
    }
    #[test]
    fn security_played_majiramon_uses_caster_next_opponent_end() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::kaiser_game(owner, "EX3-032", "ST3-11");
            game.players[owner]
                .battle
                .push(witness::instance(2, &["EX5-041"]));
            let before = game.memory;
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::kaiser_play(&mut engine, &registry),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert_eq!(
                engine.game().memory,
                before + if owner == 0 { 2 } else { -2 },
                "the independent Four Sovereigns memory gain still resolves"
            );
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                10,
                Property::SecurityAttack(-2)
            ));
            for _ in 0..2 {
                assert_eq!(
                    witness::act(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
                assert!(
                    crate::has_keyword(engine.game(), &registry, 10, Property::SecurityAttack(-2)),
                    "the caster's next opponent end governs the opponent-owned recipient"
                );
            }
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert!(!crate::has_keyword(
                engine.game(),
                &registry,
                10,
                Property::SecurityAttack(-2)
            ));
        }
    }
}
