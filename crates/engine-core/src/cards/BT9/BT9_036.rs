//! BT9-036 Gatomon (X Antibody)（テイルモンX抗体） — Yellow Digimon, Lv.4, DP 5000, play cost 4, Champion,
//! [Holy Beast]/[X Antibody], Vaccine.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Gatomon]
//! Inherited: [When Attacking] If you have 3 or more security cards, 1 of your opponent's Digimon
//!            gets -2000 DP for the turn.
//! Security: (none)
//!
//! - digivolve: printed "Yellow Lv.3 cost 2" + [Special Digivolution Condition] "[Digivolve] 0 from
//!   [Gatomon]" (bare-bracket EXACT name).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_036::DEBUFF_PICK;

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    // "If you have 3 or more security cards" — the controller's own security stack.
    if ctx.game.security_len(ctx.controller) < 3 {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DEBUFF_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-036",
    name: "テイルモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Gatomon] — bare-bracket exact name.
        DigivolveReq {
            cost: 0,
            name_exact: Some("テイルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If you have 3 or more security cards, 1 of your opponent's Digimon gets -2000 DP for the turn.",
            "【アタック時】自分のセキュリティが3枚以上のとき、このターンの間、相手のデジモン1体をDP-2000。",
            "【攻擊時】我方安全區有3張卡片以上時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
            "【攻击时】当我方持有3张或更多的安防卡牌时，本回合中，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // Inherited [When Attacking] with ≥3 security: an opponent Digimon gets -2000 DP for the turn.
    #[test]
    fn inherited_debuff_with_three_security() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        // Gatomon X buried under a Lv.5 host (inherited box live). Attack the player.
        g.players[0]
            .battle
            .push(inst(1, &["BT9-036", "T-HOST"], false));
        g.players[0].security = vec!["T-SEC".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            4000,
            "6000 - 2000"
        );
    }

    // Below 3 security: no debuff offered.
    #[test]
    fn no_debuff_below_three_security() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT9-036", "T-HOST"], false));
        g.players[0].security = vec!["T-SEC".into(); 2];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseDigimon { .. }
            ) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(gates, 0, "no debuff pick below 3 security");
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            6000,
            "DP unchanged"
        );
    }
}
