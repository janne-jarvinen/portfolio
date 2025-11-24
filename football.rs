use std::time::Instant;
use rand::Rng;


fn do_game(mut team1: [i32; 3], mut team2: [i32; 3]) -> [[i32; 3]; 2] {
    // simulates one game, adds points, GF, GA to stat block

    // create a random result with max 3 goals for each team
    // this creates a fairly realistic ratio of ~25% draws"
    let score1 = rand::rng().random_range(0..=3);
    let score2 = rand::rng().random_range(0..=3);

    // add goals for and against into both stat blocks
    team1[1] += score1;
    team2[1] += score2;

    team1[2] += score2;
    team2[2] += score1;

    // add 3 points to winner or 1 for both for draw
    if score1 > score2 {
        team1[0] += 3;
    } else if score2 > score1 {
        team2[0] += 3;
    } else {
        team1[0] += 1;
        team2[0] += 1;
    }
    //println!("Game results: {:?}, {:?}", team1, team2);
    return [team1, team2];
}


fn do_group() -> [i32; 3] {
    // stat block has points, GF, GA for each team
    let mut group: [[i32; 3]; 4] = [[0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0]];
    let mut temp: [[i32; 3]; 2];

    // simulate all the games in arbitrary four team group
    temp = do_game(group[0], group[1]);
    group[0] = temp[0]; group[1] = temp[1];
    temp = do_game(group[0], group[2]);
    group[0] = temp[0]; group[2] = temp[1];
    temp = do_game(group[0], group[3]);
    group[0] = temp[0]; group[3] = temp[1];
    temp = do_game(group[1], group[2]);
    group[1] = temp[0]; group[2] = temp[1];
    temp = do_game(group[1], group[3]);
    group[1] = temp[0]; group[3] = temp[1];
    temp = do_game(group[2], group[3]);
    group[2] = temp[0]; group[3] = temp[1];

    group.sort();
    // Note: we get GF as a tie breaker automatically,
    // but GA works wrong now: automatic sort still thinks high is good

    // println!("Group results: {:?}", group);

    // return third place team (counting up from last)
    return group[1];
}

fn do_iteration() -> bool {
    // simulate 24 teams in 6 groups
    // each group returns the third placed team's stat block
    // this function returns true if a team would get eliminated with 4 points

    let mut thirds: [[i32; 3]; 6] = [
        do_group(),
        do_group(),
        do_group(),
        do_group(),
        do_group(),
        do_group(),
    ];

    thirds.sort();
    
    //println!("Third placed table: {:?}", thirds);

    if thirds[1][0] == 4 {
        return true;
    } else {
        return false;
    }
}

fn main() {
    let start = Instant::now();

    let limit = 100000; // edit this to determine number of iterations

    let mut hits = 0;
    let mut counter = 0;

    while counter < limit {
        if do_iteration() {
            hits += 1
        }
        counter += 1;
    }

    println!("Number of hits: {hits} out of {limit} iterations.");
    
    let duration = start.elapsed();
    println!("The program ran for: {:?}", duration);
}
