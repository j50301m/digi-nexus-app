//! BT8-025 Hookmon（フックモン） — Blue/Black Digimon, Lv.4, DP 5000, play cost 5, Champion, [Mutant], Virus.
//! Digivolve: Blue/Black Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [When Attacking] Trash the bottom digivolution card of 1 of your opponent's Digimon.
//! Security: (none)
//!
//! Inherited `[When Attacking]` (live while Hookmon is a digivolution card under the attacker) —
//! the SAME box as BT3-023 Angemon: pick any 1 opponent Digimon and trash its bottom digivolution
//! card (`Op::TrashBottomDigivolution { count: Declared::Fixed(1), digiburst: false }`). Mandatory if the opponent
//! has any Digimon; a bare target (no digivolution cards) is a no-op (the op trashes nothing from a
//! 1-card stack). 2-colour card, so the printed Lv.3 line accepts a Blue OR Black source.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_025::TRASH_BOTTOM_PROMPT;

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
    number: "BT8-025",
    name: "フックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    // 2-colour card: the printed Lv.3 line accepts a Blue OR Black source (§8-1-2-1 OR), so two
    // single-colour lines (the ST10-04 convention; `digivolve_line_ok` ANDs a line's `colors`).
    digivolve: &[
        DigivolveReq {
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
        },
        DigivolveReq {
            colors: &[Color::Black],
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
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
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

    // A blue Lv.3 host that Hookmon sits under; it attacks while Hookmon is a digivolution card.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // An opponent Digimon WITH a digivolution card (so the bottom under-card can be trashed).
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "Otopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "Oundmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn inherited_when_attacking_trashes_opp_bottom_dig() {
        // Host over Hookmon attacks the player; the inherited box trashes the opponent's bottom
        // digivolution card (the under-card OPP_UNDER, leaving the Lv.4 top bare).
        let reg = Registry::new(vec![&CARD, &HOST, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT8-025", "T-HOST"])); // Hookmon as a dig card
        g.players[1].battle.push(stack_of(2, &["T-OUND", "T-OTOP"])); // 1 dig card under the top
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("target survives");
        assert_eq!(
            opp.stack(),
            vec!["T-OTOP".to_string()],
            "bottom digivolution card trashed"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OUND".to_string()),
            "under-card went to trash"
        );
    }
}
