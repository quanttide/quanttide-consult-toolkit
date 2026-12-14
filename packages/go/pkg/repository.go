package quanttide_consult

import "context"

// SolutionRepository 方案存取的 Port：库定义、应用实现、库调用，
// 按 DDD 仓储模式模仿一个方案集合，只做存取、不掺业务规则。
type SolutionRepository interface {
	List(ctx context.Context, parent string) ([]Solution, RepositoryError)
	Get(ctx context.Context, id string) (*Solution, RepositoryError)
	Create(ctx context.Context, solution Solution) (Solution, RepositoryError)
	Update(ctx context.Context, id string, solution Solution) (Solution, RepositoryError)
	Delete(ctx context.Context, id string) RepositoryError
}
