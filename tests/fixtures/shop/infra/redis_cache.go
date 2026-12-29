package infra

import (
	"context"
	"time"

	"github.com/redis/go-redis/v9"
)

// RedisCache is a TTL cache backed by a Redis cluster connection pool.
type RedisCache struct {
	rdb *redis.Client
	ttl time.Duration
}

func (c *RedisCache) Get(ctx context.Context, key string) (string, error) {
	return c.rdb.Get(ctx, key).Result()
}

func (c *RedisCache) Set(ctx context.Context, key string, value string) error {
	return c.rdb.Set(ctx, key, value, c.ttl).Err()
}

func (c *RedisCache) Invalidate(ctx context.Context, key string) error {
	return c.rdb.Del(ctx, key).Err()
}
