//! BT6-040 Mistymon（ミスティモン） — Yellow Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Magic Warrior], Virus.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When a card is removed from your security stack, 1 of your
//!            opponent's Digimon gets -2000 DP for the turn.
//! Security: (none)
//!
//! References: Q1426, §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_040::DP_DOWN_PICK;

fn inherited_on_security_removed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "removed from YOUR security stack"
    }
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_DOWN_PICK)?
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
    number: "BT6-040",
    name: "ミスティモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MAGIC_WARRIOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When a card is removed from your security stack, 1 of your opponent's Digimon gets -2000 DP for the turn.",
            "【自分のターン】［ターンに1回］自分のセキュリティが減ったとき、このターンの間、相手のデジモン1体のDPを-2000する。",
            "【我方回合】［每回合1次］我方安全區卡片減少時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
            "【我方的回合】[每回合1次]当我方的安防卡牌减少时，本回合中，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSecurityRemoved,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_on_security_removed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Q1426: a self-caused removal triggers — trash the controller's own security top.
    fn trash_own_security(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashSecurityTop {
                player: ctx.controller,
                n: 1,
            },
        ]))
    }
    static SELF_TRASH: CardDef = CardDef {
        number: "T-STRASH",
        name: "Selftrash",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trash_own_security(ctx),
        })],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    // [Your Turn]: removing a card from own security → debuff 1 opponent Digimon -2000 DP.
    #[test]
    fn inherited_debuffs_opponent_on_own_security_removed() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP, &SELF_TRASH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["T-STRASH".into()];
        g.players[0].battle.push(inst(1, &["BT6-040", "T-CARRY"])); // Mistymon buried
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // a 5000-DP opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
            3000,
            "opponent Digimon got -2000 DP (5000 → 3000)"
        );
    }
}
