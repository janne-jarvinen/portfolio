'''24 Team tournament sim for UEFA Euro format

The idea is to see how likely a 3rd place team is to get eliminated
even if they get 4 points in their group. In this format, most of the third
placed teams get through, only two third-placed teams are eliminated.

This is a second, more optimized version of this project. It is about 5% faster
than my first attempt, and this code is also clearer and simpler. I suspect most,
or maybe all, of the speed increase came from implementing a more logical
if-elif-else-structure in do_game().

I don't know if I can optimize this much further since there is only one loop.
Most of the code is very linear.

This was the first time I used code to answer a real question I had. :)

Nov. 2025 (Original circa summer '24)
'''

import random
import time

def main():
    start_time = time.time()

    # edit this to determine how many iterations of the simulation are done
    # 10k should take less than a second while 100k+ could take several seconds
    limit = 10000

    counter = 0
    hits = 0
    
    while counter < limit:
        if do_iteration():
            hits += 1
        counter += 1

    print(f'{hits} hits out of {limit} iterations.')
    print('--- %s seconds ---' % round((time.time() - start_time), 2))

def do_iteration():
    # simulate 24 teams in 6 groups
    # each group returns the third placed team's stat block
    # this function returns true if a team would get eliminated with 4 points

    thirds = [
        do_group(), do_group(), do_group(),
        do_group(), do_group(), do_group()
        ]
    thirds.sort()

    if (thirds[1][0] == 4): return True
    # the sort is bottom up, so 2nd to last team is found at index[1]

def do_group():
    # stat block has points, GF, GA for each team
    group = [[0,0,0], [0,0,0], [0,0,0],[0,0,0,]]
    
    # simulate all the games in arbitrary four team group
    do_game(group[0],group[1])
    do_game(group[0],group[2])
    do_game(group[0],group[3])
    do_game(group[1],group[2])
    do_game(group[1],group[3])
    do_game(group[2],group[3])
    
    # sort the teams
    group.sort()
    # Note: no goal difference or any tie breaks implemented for now

    # return third place team (counting up from last)
    return group[1]

def do_game(team1,team2):
    # simulates one game, adds points, GF, GA to stat block
    
    # create a random result with max 3 goals for each team
    # this creates a fairly realistic ratio of ~25% draws"
    score1 = random.randint(0,3)
    score2 = random.randint(0,3)

    # debug output:
    # print('Score: '+str(score1)+' - '+str(score2))

    # add goals for and against into both stat blocks
    team1[1] += score1
    team2[1] += score2

    team1[2] += score2
    team2[2] += score1

    # add 3 points to winner or 1 for both for draw
    if score1 > score2:
        team1[0] += 3

    elif score2 > score1:
        team2[0] += 3
    
    else:
        team1[0] += 1
        team2[0] += 1

if __name__ == "__main__":
    main()
