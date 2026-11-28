//! BT9-038 Pegasusmon（ペガスモン） — Yellow/Blue Digimon, Lv.4, DP 5000, play cost 5, Armor Form, [Holy Beast],
//! Free.
//! Digivolve: Yellow Lv.3: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 2 from [Patamon]
//!         ＜Armor Purge＞ (When this Digimon would be deleted, you may trash the top card of this
//!           Digimon to prevent that deletion.)
//!         [When Digivolving] 1 of your opponent's Digimon gains ＜Security Attack -1＞ (This Digimon
//!           checks 1 fewer security cards) until the end of your opponent's turn.
//! Inherited: (none)
//! Security: (none)
//!
//! - colours: Yellow/Blue (printed `colors`); the single digivolve source line is Yellow Lv.3 cost 3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_038::GRANT_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &GRANT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![iid],
        keyword: Kw::SecurityAttack(-1),
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-038",
    name: "ペガスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 2 from [Patamon] — bare-bracket exact name.
        DigivolveReq {
            cost: 2,
            name_exact: Some("パタモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] 1 of your opponent's Digimon gains ＜Security Attack -1＞ (This Digimon checks 1 fewer security cards) until the end of your opponent's turn.",
            "【進化時】次の相手のターン終了まで、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックする枚数-1）を与える。",
            "【進化時】在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認的張數-1）。",
            "【进化时】直到下个对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PATAMON: CardDef = CardDef {
        number: "T-PATA",
        name: "パタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red], // off-colour so only the exact-name armor line satisfies
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Digivolve] 2 from [Patamon] (armor): an off-colour Patamon source up for 2; then the chosen
    // opponent Digimon gains ＜Security Attack -1＞.
    #[test]
    fn armor_evo_then_grants_security_attack_minus_one() {
        let reg = Registry::new(vec![&CARD, &PATAMON, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PATA"]));
        g.players[0].hand = vec!["BT9-038".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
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
        assert!(
            crate::has_keyword(e.committed(), &reg, 10, Property::SecurityAttack(-1)),
            "the chosen opponent Digimon gained ＜Security Attack -1＞"
        );
    }

    // ＜Armor Purge＞ is printed; colours are Yellow + Blue.
    #[test]
    fn has_armor_purge_and_two_colors() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT9-038"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::ArmorPurge));
        assert_eq!(CARD.colors, &[Color::Yellow, Color::Blue]);
    }
}
