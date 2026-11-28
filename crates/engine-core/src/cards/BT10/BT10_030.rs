//! BT10-030 Tinkermon（ティンカーモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, Virus, [Fairy].
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [On Play] 1 of your opponent's level 5 or lower Digimon gains ＜Security Attack -1＞ until
//!         the end of your opponent's turn.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Play]`: a mandatory single pick over opponent Lv.≤5 Digimon, granting ＜Security Attack -1＞
//! until the opponent's turn ends. Q1952: the Lv.≤5 is a SNAPSHOT at activation — the grant is a
//! plain `Op::GrantKeyword` buff, so a target that later becomes Lv.6+ keeps the keyword (the engine
//! never re-checks the level). No Lv.≤5 target ⇒ nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_030::TARGET_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(5),
        false,
        &TARGET_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(-1),
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-030",
    name: "ティンカーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FAIRY],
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
            "[On Play] 1 of your opponent's level 5 or lower Digimon gains ＜Security Attack -1＞ until the end of your opponent's turn. (This Digimon checks 1 fewer security cards.)",
            "【登場時】次の相手のターン終了まで、Lv.5以下の相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックする枚数-1）を与える。",
            "【登場時】在下一個對方回合結束前，造成對方1隻Lv.5以下的數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認的張數-1）。",
            "【登场时】直到下个对方的回合结束为止，给与对方1只等级不高于Lv.5的数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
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

    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: grant ＜Security Attack -1＞ to an opponent Lv.5 Digimon.
    #[test]
    fn on_play_grants_security_attack_minus_one() {
        let reg = Registry::new(vec![&CARD, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT10-030".into()];
        g.players[1].battle.push(inst(10, &["T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 10, Property::SecurityAttack(-1)),
            "granted ＜Security Attack -1＞"
        );
    }

    // [On Play]: only a Lv.6 opponent → no legal target, no grant.
    #[test]
    fn on_play_no_target_above_five() {
        let reg = Registry::new(vec![&CARD, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT10-030".into()];
        g.players[1].battle.push(inst(10, &["T-O6"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no Lv.≤5 target → no decision");
        assert!(!crate::has_keyword(
            e.committed(),
            &reg,
            10,
            Property::SecurityAttack(-1)
        ));
    }
}
