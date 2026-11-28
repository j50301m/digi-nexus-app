//! BT3-023 Angemon（エンジェモン） — Blue Digimon, Lv.4, DP 3000, play cost 4, Champion, [Angel], Vaccine.
//! Digivolve: Lv.3 Blue: Cost 2.
//! Effect: (none)
//! Inherited: [When Attacking] Trash the bottom digivolution card of 1 of your opponent's Digimon.
//! Security: (none)
//!
//! Inherited `[When Attacking]` (live while Angemon is a digivolution card under the attacker):
//! pick any 1 opponent Digimon and trash its bottom digivolution card
//! (`Op::TrashBottomDigivolution { count: Declared::Fixed(1), digiburst: false }`, ST2-06 pattern). Mandatory if any; empty board ⇒
//! no-op.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_023::TRASH_BOTTOM_PROMPT;

fn inherited_trash_bottom(ctx: &Ctx) -> RunResult {
    let target =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_BOTTOM_PROMPT)?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::TrashBottomDigivolution {
                iid,
                count: Declared::Fixed(1),
            })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-023",
    name: "エンジェモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::ANGEL],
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
            "[When Attacking] Trash the bottom digivolution card of 1 of your opponent's Digimon.",
            "【アタック時】相手のデジモン1体の進化元を、下から1枚破棄する。",
            "【攻擊時】從最下面廢除對方1隻數碼寶貝的進化元卡1張。",
            "【攻击时】丢弃对方1只数码宝贝最下方的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_trash_bottom(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The host (a Lv.5 over Angemon) attacks; the inherited box trashes the chosen opponent's
    // bottom digivolution card.
    #[test]
    fn inherited_when_attacking_trashes_bottom() {
        let reg = Registry::new(vec![&CARD, &TOP, &EGG, &FOE, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT3-023", "T-TOP"])); // host, Angemon under-card
        g.players[1].battle.push(inst(20, &["T-EGG", "T-FOE"])); // bottom = Eggmon
        g.players[1].security = vec!["T-LOW".into()]; // 1000 — the 7000 attacker survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .unwrap()
                .stack(),
            vec!["T-FOE"],
            "the bottom digivolution card (Eggmon) was trashed"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG"));
    }
}
