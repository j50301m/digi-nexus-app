//! BT22-003 Tapmon（タップモン） — Digi-Egg / Yellow / Lv.2 / Appmon / Entertainment attr / [Tap].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When this Digimon gets linked, 1 of your opponent's Digimon
//!            gets -2000 DP for the turn.
//! Security: (none)
//!
//! References: Q4528, §2, §2-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_003::DP_PICK;

fn inherited_on_linked_debuff(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -2000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT22-003",
    name: "タップモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::TAP],
    attribute: Attribute::Entertainment,
    form: Form::Appmon,
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When this Digimon gets linked, 1 of your opponent's Digimon gets -2000 DP for the turn.",
            "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、ターン終了まで、相手のデジモン1体をDP-2000。",
            "【我方回合】［每回合1次］此數碼寶貝連線時，在回合結束前，對方1隻數碼寶貝的DP值-2000。",
            "【我方的回合】[每回合1次]当此数码宝贝进行链接时，直到回合结束为止，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::new(
        When::AnyLinked,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_on_linked_debuff(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier (Appmon host) — the [Appmon] trait satisfies the link card's ＜Link＞ [Appmon] condition.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // An [Appmon] link card in hand (the thing plugged into the host) — it CARRIES the ＜Link＞ box
    // (the LinkReq describing what the host must be), so it is a legal `LinkSource`.
    static LINKER: CardDef = CardDef {
        number: "T-LNK",
        name: "Linkermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 1000,
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A card linked INTO the carrier (host, carrying Tapmon) → an opponent Digimon gets -2000 DP.
    #[test]
    fn linked_host_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &HOST, &LINKER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-003", "T-HOST"])); // carrier with Tapmon buried
        g.players[0].hand = vec!["T-LNK".into()]; // the [Appmon] link card
        g.players[1].battle.push(inst(10, &["T-FOE"])); // the foe to debuff (5000 → 3000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000 - 2000,
            "the opponent Digimon got -2000 DP for the turn when the host was linked"
        );
    }
}
