//! ST19-12 Cendrillmon（サンドリモン） — Yellow Digimon, Lv.6, DP 11000, play cost 11, Mega, [Puppet][LIBERATOR],
//! Virus.
//! Digivolve: Yellow Lv.5: Cost 3.
//! Effect: ＜Overclock ([Puppet] Trait)＞ (At the end of your turn, by deleting 1 of your Tokens or
//!         other [Puppet] trait Digimon, this Digimon may attack a player without suspending.)
//!         ＜Blocker＞ (This Digimon can block in the blocker timing.)
//!         [When Digivolving] You may play 2 [Familiar] Tokens.
//!         ([Familiar] Token: Digimon/Yellow/3000 DP/"[On Deletion] 1 of your opponent's Digimon gets
//!         -3000 DP for the turn.")
//!
//! - properties: ＜Overclock ([Puppet])＞ (W1) + ＜Blocker＞ (§16-5) printed icons.
//! - effect[0] `[When Digivolving]`: optional — play 2 [Familiar] Tokens (W2, `Op::CreateToken`,
//!   registry key "ST19-Familiar"). Each token is "played by an effect" so ST19-14 Arisa can react.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st19_12::GATE;

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "ST19-Familiar".to_string(),
        count: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST19-12",
    name: "サンドリモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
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
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    properties: &[
        Property::Overclock {
            trait_: "パペット型",
        },
        Property::Blocker,
    ],
    effect_texts: &[EffectText {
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
            "[When Digivolving] You may play 2 [Familiar] Tokens. (Digimon/Yellow/3000 DP/\"[On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.\")",
            "【進化時】「使い魔」（デジモン・黄・DP3000・【消滅時】ターン終了まで、相手のデジモン1体をDP-3000。）トークン2体を登場できる。",
            "【進化時】2隻「使魔」(數碼寶貝・黃・DP3000・【消滅時】在回合結束前，對方1隻數碼寶貝的DP值-3000。)的指示物可以登場。",
            "【进化时】可以登场2张“使魔”（数码宝贝·黄色·DP3000·【消灭时】直到回合结束为止，对方1只数码宝贝的DP-3000。）的替代卡。",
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

    // The [Familiar] token def (registry key "ST19-Familiar") — mirrors cards/ST19/ST19_Familiar.rs.
    use crate::cards::card_st19_familiar::CARD as FAMILIAR;

    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolving a Lv.5 into Cendrillmon and opting in creates 2 [Familiar]
    // tokens (3000-DP yellow Digimon) on the field.
    #[test]
    fn when_digivolving_plays_two_familiar_tokens() {
        let reg = Registry::new(vec![&CARD, &LV5, &FAMILIAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-L5"])];
        g.players[0].hand = vec!["ST19-12".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tokens = c.players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(|x| x.as_str()) == Some("ST19-Familiar"))
            .count();
        assert_eq!(tokens, 2, "2 [Familiar] tokens were played by the effect");
    }
}
