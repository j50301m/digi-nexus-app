//! EX4-012 VictoryGreymon（ビクトリーグレイモン） — digimon / red / Lv.6 / DP 12000 / play 12 / Mega / Vaccine / [Dragonkin].
//! Digivolve: colors red; cost 4; level 5.
//! Effect: 【進化時】DP6000以下の相手のデジモン1体を消滅させる。相手のデジモン1体ごとに、このDP消滅効果の上限+2000。【お互いのターン】[ターンに1回]相手のデジモンが消滅したとき、自分のテイマーがいるなら、最もDPの高い相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_012::DELETE_CAP_PICK;
use crate::decision::prompt::catalog::ex4_012::DELETE_HIGHEST_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let opp_count = ctx.all_digimons(Filter::opponent_digimon()).len() as i32;
    let cap = CardNumber::new(6000_i32).plus(CardNumber::new(opp_count).times(2000));
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| ctx.dp(iid) <= cap.plus(ctx.dp_deletion_cap_bonus()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_CAP_PICK)?
        .first()
    {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid: iid.clone() }])),
        None => Ok(Outcome::Nothing),
    }
}

fn on_opponent_deleted(ctx: &Ctx) -> RunResult {
    if !ctx
        .event
        .deletions()
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.as_ref().is_some_and(|f| f.is_digimon))
    {
        return Ok(Outcome::Nothing);
    }

    // "if you have a Tamer in play".
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| d.is_tamer()) {
        return Ok(Outcome::Nothing);
    }
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let max_dp = CardNumber::highest(opps.iter().map(|iid| ctx.dp(iid)));
    if !max_dp.exists() {
        return Ok(Outcome::Nothing);
    }
    let ties: Vec<Iid> = opps
        .into_iter()
        .filter(|iid| ctx.dp(iid) == max_dp)
        .collect();
    let target = if ties.len() == 1 {
        ties.first().cloned()
    } else {
        ctx.pick_from_iids_prompt(ties, 1, 1, &DELETE_HIGHEST_PICK)?
            .first()
            .cloned()
    };
    match target {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX4-012",
    name: "ビクトリーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】［每回合1次］",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an opponent's Digimon is deleted, if you have a Tamer in play, delete 1 of your opponent's Digimon with the highest DP.",
                "【お互いのターン】[ターンに1回]相手のデジモンが消滅したとき、自分のテイマーがいるなら、最もDPの高い相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］對方的數碼寶貝消滅時，若場上存在我方馴獸師，消滅對方1隻DP值最高的數碼寶貝。",
                "【双方的回合】［每回合1次］当对方的数码宝贝被消灭时，若我方的场上存在驯兽师，则消灭对方1只DP最高的数码宝贝。",
            ),
        },
        EffectText {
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
                "[When Digivolving] Delete 1 of your opponent's Digimon with 6000 DP or less. For every Digimon your opponent has in play, add 2000 to the maximum this DP-based deletion effect can delete.",
                "【進化時】DP6000以下の相手のデジモン1体を消滅させる。相手のデジモン1体ごとに、このDP消滅効果の上限+2000。",
                "【進化時】消滅對方1隻DP值6000以下的數碼寶貝。對方每有1隻數碼寶貝，此DP消滅效果的上限+2000。",
                "【进化时】消灭对方1只DP不高于6000的数码宝贝。对方的场上每存在1只数码宝贝，此DP消灭效果的上限+2000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opponent_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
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

    #[test]
    fn digivolving_deletes_within_boosted_cap_then_chains_highest() {
        let reg = Registry::new(vec![&CARD, &SRC, &TAMER, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // digivolve source (red Lv.5)
        g.players[0].battle.push(inst(2, &["T-TAM"])); // a Tamer in play
        g.players[0].hand = vec!["EX4-012".into()];
        g.players[0].deck = vec!["T-SML".into(), "T-SML".into()];
        // Two opponent Digimon: DP-4000 (deletable at cap 6000+2*2000=10000) and DP-11000 (highest).
        g.players[1].battle.push(inst(10, &["T-SML"]));
        g.players[1].battle.push(inst(11, &["T-BIG"]));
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // [When Digivolving] delete the DP-4000
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[When Digivolving] deleted DP-4000"
        );
        // The deletion of iid 10 fired the [All Turns] box → delete the highest-DP opp (iid 11, the
        // only remaining opp) since a Tamer is in play.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the deletion chained into deleting the highest-DP opponent Digimon"
        );
    }
}
